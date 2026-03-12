//! sshl - SSH Lazy: Entry point and CLI parsing.

use clap::Parser;
use std::path::PathBuf;

use sshl::app::config;
use sshl::cli::args::{Cli, Commands, ConfigAction, DbAction, GistAction};
use sshl::cli::commands;
use sshl::clipboard::manager as clipboard;
use sshl::ui::components::modals::yank_menu::{build_yank_content, YankAction};
use sshl::utils::error::Result;

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Determine config path
    let config_path = cli
        .config
        .map(PathBuf::from)
        .unwrap_or_else(config::config_path);

    // Load configuration
    let app_config = config::load_config(&config_path)?;

    // Determine database path
    let db_path = config::database_path();

    // Handle subcommands
    match cli.command {
        Some(Commands::Config { action }) => match action {
            ConfigAction::Validate => {
                let valid = commands::config_validate(&config_path)?;
                if !valid {
                    std::process::exit(2);
                }
            }
            ConfigAction::Show => {
                commands::config_show(&config_path)?;
            }
            ConfigAction::Reset { backup, force: _ } => {
                commands::config_reset(&config_path, backup)?;
            }
            ConfigAction::Edit => {
                commands::config_edit(&config_path, Some(&app_config.general.editor))?;
            }
        },
        Some(Commands::Db { action }) => match action {
            DbAction::ClearHistory { force: _ } => {
                commands::db_clear_history(&db_path)?;
            }
            DbAction::ClearCache => {
                commands::db_clear_cache(&db_path)?;
            }
            DbAction::Stats => {
                commands::db_stats(&db_path)?;
            }
            DbAction::Vacuum => {
                commands::db_vacuum(&db_path)?;
            }
        },
        Some(Commands::Gist { action }) => match action {
            GistAction::Push {
                force: _,
                message: _,
            } => {
                println!("Gist push requires authentication. Run 'sshl gist auth' first.");
            }
            GistAction::Pull {
                force: _,
                backup: _,
            } => {
                println!("Gist pull requires authentication. Run 'sshl gist auth' first.");
            }
            GistAction::Status => {
                println!("Gist sync status: not configured");
                if !app_config.gist.gist_id.is_empty() {
                    println!("  Gist ID: {}", app_config.gist.gist_id);
                }
            }
            GistAction::Auth => {
                println!("Enter your GitHub Personal Access Token (PAT):");
                println!("  Token should have 'gist' scope.");
                println!("  Create one at: https://github.com/settings/tokens");
            }
        },
        None => {
            // Launch TUI
            run_tui(&app_config, &db_path, cli.theme, cli.ssh_config)?;
        }
    }

    Ok(())
}

fn run_tui(
    _config: &config::AppConfig,
    _db_path: &std::path::Path,
    _theme_override: Option<String>,
    _ssh_config_override: Option<String>,
) -> Result<()> {
    use crossterm::{
        event::{self, Event, KeyCode, KeyEventKind},
        execute,
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    };
    use ratatui::prelude::*;
    use sshl::app::state::*;
    use sshl::search::filter::combined_filter;
    use sshl::ssh::command_builder::SshCommandBuilder;
    use sshl::ssh::config_parser;
    use sshl::ssh::executor;
    use sshl::storage::{database, history};
    use sshl::ui::components::connection_table::{format_relative_time, RowData};
    use sshl::ui::renderer::{self, RenderData};
    use sshl::ui::theme::Theme;
    use sshl::utils::keymap;

    // Load SSH config
    let ssh_config_path = _ssh_config_override
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(config::ssh_config_path);
    let all_hosts = if ssh_config_path.exists() {
        config_parser::parse_ssh_config(&ssh_config_path).unwrap_or_default()
    } else {
        Vec::new()
    };

    // Open database
    let db = database::open_database(_db_path)?;

    // Determine theme
    let theme_name = _theme_override.as_deref().unwrap_or(&_config.theme.preset);
    let theme = if theme_name == "custom" {
        Theme::from_config(&_config.theme.colors)
    } else {
        Theme::from_preset(theme_name)
    };

    // Setup terminal
    enable_raw_mode().map_err(|e| sshl::utils::error::SshlError::Terminal(e.to_string()))?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)
        .map_err(|e| sshl::utils::error::SshlError::Terminal(e.to_string()))?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)
        .map_err(|e| sshl::utils::error::SshlError::Terminal(e.to_string()))?;

    let mut state = AppState::new();
    state.show_preview = _config.preview.show_by_default;

    loop {
        // Filter hosts based on search query
        let filtered_indices = combined_filter(&all_hosts, &state.search_query);
        let filtered_hosts: Vec<_> = filtered_indices
            .iter()
            .map(|&i| all_hosts[i].clone())
            .collect();

        // Clamp selection index when list size changes (bug fix #5)
        state.clamp_selection(filtered_hosts.len());

        // Build render data with connection history
        let mut row_data: Vec<RowData> = Vec::new();
        let mut connection_counts: Vec<i64> = Vec::new();
        let mut last_used_strings: Vec<String> = Vec::new();

        for host in &filtered_hosts {
            if let Ok(Some(record)) = history::get_connection(&db, &host.name) {
                row_data.push(RowData {
                    last_used: format_relative_time(record.last_connected_at),
                    connection_count: record.connection_count,
                });
                connection_counts.push(record.connection_count);
                last_used_strings.push(format_relative_time(record.last_connected_at));
            } else {
                row_data.push(RowData::default());
                connection_counts.push(0);
                last_used_strings.push("-".to_string());
            }
        }

        let render_data = RenderData {
            hosts: filtered_hosts.clone(),
            row_data,
            connection_counts,
            last_used_strings,
        };

        // Render
        terminal
            .draw(|frame| {
                renderer::render(frame, &state, _config, &theme, &render_data);
            })
            .map_err(|e| sshl::utils::error::SshlError::Render(e.to_string()))?;

        // Handle events
        if event::poll(std::time::Duration::from_millis(100))
            .map_err(|e| sshl::utils::error::SshlError::Terminal(e.to_string()))?
        {
            if let Event::Key(key) =
                event::read().map_err(|e| sshl::utils::error::SshlError::Terminal(e.to_string()))?
            {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                // Handle Esc uniformly: double-Esc in Normal = quit
                if key.code == KeyCode::Esc {
                    if state.handle_esc() {
                        state.should_quit = true;
                    }
                } else {
                    // Clear double-esc tracker on any other key
                    state.last_esc_time = None;

                    match &state.mode {
                        AppMode::Insert => {
                            // Ctrl+j/Ctrl+k navigate the table in Insert mode
                            let insert_action = keymap::map_insert_key(key);
                            if insert_action != keymap::Action::None {
                                // Handle navigation actions
                                match insert_action {
                                    keymap::Action::MoveUp => state.move_up(),
                                    keymap::Action::MoveDown => {
                                        state.move_down(filtered_hosts.len())
                                    }
                                    _ => {}
                                }
                            } else {
                                // Handle normal insert mode keys
                                match key.code {
                                    KeyCode::Up => state.move_up(),
                                    KeyCode::Down => state.move_down(filtered_hosts.len()),
                                    KeyCode::Enter => {
                                        if let Some(host) = filtered_hosts.get(state.selected_index)
                                        {
                                            // Record connection to database
                                            let _ = history::record_connection(&db, &host.name);

                                            let builder = SshCommandBuilder::from_host(host);
                                            disable_raw_mode().ok();
                                            execute!(std::io::stdout(), LeaveAlternateScreen).ok();
                                            let _ = executor::execute_ssh(&builder);
                                            enable_raw_mode().map_err(|e| {
                                                sshl::utils::error::SshlError::Terminal(
                                                    e.to_string(),
                                                )
                                            })?;
                                            execute!(terminal.backend_mut(), EnterAlternateScreen)
                                                .map_err(|e| {
                                                    sshl::utils::error::SshlError::Terminal(
                                                        e.to_string(),
                                                    )
                                                })?;
                                            terminal.clear().map_err(|e| {
                                                sshl::utils::error::SshlError::Render(e.to_string())
                                            })?;
                                        }
                                    }
                                    KeyCode::Char(c) => state.search_query.push(c),
                                    KeyCode::Backspace => {
                                        state.search_query.pop();
                                    }
                                    _ => {}
                                }
                            }
                        }
                        AppMode::Normal => {
                            let action = keymap::map_normal_key(key);
                            match action {
                                keymap::Action::Quit => {
                                    state.should_quit = true;
                                }
                                keymap::Action::MoveUp => state.move_up(),
                                keymap::Action::MoveDown => state.move_down(filtered_hosts.len()),
                                keymap::Action::Connect => {
                                    if let Some(host) = filtered_hosts.get(state.selected_index) {
                                        // Record connection to database
                                        let _ = history::record_connection(&db, &host.name);

                                        let builder = SshCommandBuilder::from_host(host);
                                        disable_raw_mode().ok();
                                        execute!(std::io::stdout(), LeaveAlternateScreen).ok();
                                        let _ = executor::execute_ssh(&builder);
                                        enable_raw_mode().map_err(|e| {
                                            sshl::utils::error::SshlError::Terminal(e.to_string())
                                        })?;
                                        execute!(terminal.backend_mut(), EnterAlternateScreen)
                                            .map_err(|e| {
                                                sshl::utils::error::SshlError::Terminal(
                                                    e.to_string(),
                                                )
                                            })?;
                                        terminal.clear().map_err(|e| {
                                            sshl::utils::error::SshlError::Render(e.to_string())
                                        })?;
                                    }
                                }
                                keymap::Action::EnterInsert => state.to_insert(),
                                keymap::Action::FocusSearch => {
                                    state.focus = Focus::SearchBar;
                                    state.to_insert();
                                }
                                keymap::Action::FocusTable => {
                                    state.focus = Focus::Table;
                                    state.to_normal();
                                }
                                keymap::Action::TogglePreview => state.toggle_preview(),
                                keymap::Action::YankPrefix => state.to_pending(PendingKey::Yank),
                                keymap::Action::SortPrefix => state.to_pending(PendingKey::Sort),
                                keymap::Action::Edit => {
                                    let editor =
                                        executor::get_editor(Some(&_config.general.editor));
                                    let file = ssh_config_path.to_string_lossy().to_string();
                                    // Determine line number from selected host
                                    let line = filtered_hosts
                                        .get(state.selected_index)
                                        .map(|h| h.line_number)
                                        .unwrap_or(1);
                                    disable_raw_mode().ok();
                                    execute!(std::io::stdout(), LeaveAlternateScreen).ok();
                                    let _ = executor::open_editor(&editor, &file, line);
                                    enable_raw_mode().map_err(|e| {
                                        sshl::utils::error::SshlError::Terminal(e.to_string())
                                    })?;
                                    execute!(terminal.backend_mut(), EnterAlternateScreen)
                                        .map_err(|e| {
                                            sshl::utils::error::SshlError::Terminal(e.to_string())
                                        })?;
                                    terminal.clear().map_err(|e| {
                                        sshl::utils::error::SshlError::Render(e.to_string())
                                    })?;
                                }
                                keymap::Action::PortForward => {
                                    state.reset_port_forward();
                                    state.to_modal(ModalType::PortForwarding);
                                }
                                _ => {}
                            }
                        }
                        AppMode::Pending(pending) => {
                            let action = match pending {
                                PendingKey::Yank => keymap::map_yank_key(key),
                                PendingKey::Sort => keymap::map_sort_key(key),
                            };
                            match action {
                                keymap::Action::YankHostname => {
                                    if let Some(host) = filtered_hosts.get(state.selected_index) {
                                        let content =
                                            build_yank_content(host, YankAction::Hostname);
                                        if clipboard::copy_to_clipboard(&content).is_ok() {
                                            state.set_notification(format!("Copied: {}", content));
                                        } else {
                                            state.set_notification(
                                                "Failed to copy to clipboard".to_string(),
                                            );
                                        }
                                    }
                                    state.to_normal();
                                }
                                keymap::Action::YankHost => {
                                    if let Some(host) = filtered_hosts.get(state.selected_index) {
                                        let content = build_yank_content(host, YankAction::Host);
                                        if clipboard::copy_to_clipboard(&content).is_ok() {
                                            state.set_notification(format!("Copied: {}", content));
                                        } else {
                                            state.set_notification(
                                                "Failed to copy to clipboard".to_string(),
                                            );
                                        }
                                    }
                                    state.to_normal();
                                }
                                keymap::Action::YankCommand => {
                                    if let Some(host) = filtered_hosts.get(state.selected_index) {
                                        let content = build_yank_content(host, YankAction::Command);
                                        if clipboard::copy_to_clipboard(&content).is_ok() {
                                            state.set_notification(format!("Copied: {}", content));
                                        } else {
                                            state.set_notification(
                                                "Failed to copy to clipboard".to_string(),
                                            );
                                        }
                                    }
                                    state.to_normal();
                                }
                                keymap::Action::YankForward => {
                                    if let Some(host) = filtered_hosts.get(state.selected_index) {
                                        let content = build_yank_content(host, YankAction::Forward);
                                        if clipboard::copy_to_clipboard(&content).is_ok() {
                                            state.set_notification(format!("Copied: {}", content));
                                        } else {
                                            state.set_notification(
                                                "Failed to copy to clipboard".to_string(),
                                            );
                                        }
                                    }
                                    state.to_normal();
                                }
                                keymap::Action::YankRaw => {
                                    if let Some(host) = filtered_hosts.get(state.selected_index) {
                                        let content = build_yank_content(host, YankAction::Raw);
                                        if clipboard::copy_to_clipboard(&content).is_ok() {
                                            state.set_notification("Copied raw config".to_string());
                                        } else {
                                            state.set_notification(
                                                "Failed to copy to clipboard".to_string(),
                                            );
                                        }
                                    }
                                    state.to_normal();
                                }
                                keymap::Action::ExitMode => state.to_normal(),
                                _ => state.to_normal(),
                            }
                        }
                        AppMode::Modal(_) => {}
                    }
                }
            }
        }

        state.check_pending_timeout();
        state.clear_expired_notification();

        if state.should_quit {
            break;
        }
    }

    // Restore terminal
    disable_raw_mode().map_err(|e| sshl::utils::error::SshlError::Terminal(e.to_string()))?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)
        .map_err(|e| sshl::utils::error::SshlError::Terminal(e.to_string()))?;
    terminal
        .show_cursor()
        .map_err(|e| sshl::utils::error::SshlError::Terminal(e.to_string()))?;

    Ok(())
}

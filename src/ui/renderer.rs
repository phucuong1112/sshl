//! Render orchestration for the TUI.

use ratatui::Frame;

use crate::app::config::AppConfig;
use crate::app::state::AppState;
use crate::ssh::host::SshHost;
use crate::ui::components::connection_table::RowData;
use crate::ui::components::modals::port_forward;
use crate::ui::components::{connection_table, help_bar, preview_pane, search_bar};
use crate::ui::layout::calculate_layout;
use crate::ui::theme::Theme;

/// All data needed to render a frame.
pub struct RenderData {
    pub hosts: Vec<SshHost>,
    pub row_data: Vec<RowData>,
    pub connection_counts: Vec<i64>,
    pub last_used_strings: Vec<String>,
}

/// Render a complete frame.
pub fn render(
    frame: &mut Frame,
    state: &AppState,
    config: &AppConfig,
    theme: &Theme,
    data: &RenderData,
) {
    let area = frame.size();
    let show_preview = state.show_preview && config.preview.auto_hide_threshold <= area.width;
    let layout = calculate_layout(area, show_preview, config.preview.max_width_percent);

    // Search bar
    search_bar::render(
        frame,
        layout.search_bar,
        &state.search_query,
        &state.focus,
        &state.mode,
        theme,
    );

    // Connection table
    connection_table::render(
        frame,
        layout.table_area,
        &data.hosts,
        &data.row_data,
        state.selected_index,
        &state.sort_order,
        theme,
    );

    // Preview pane
    if let Some(preview_area) = layout.preview_area {
        if let Some(host) = data.hosts.get(state.selected_index) {
            let count = data
                .connection_counts
                .get(state.selected_index)
                .copied()
                .unwrap_or(0);
            let last_used = data
                .last_used_strings
                .get(state.selected_index)
                .cloned()
                .unwrap_or_else(|| "-".to_string());

            preview_pane::render(
                frame,
                preview_area,
                host,
                count,
                &last_used,
                theme,
                &config.tags,
            );
        }
    }

    // Help bar
    help_bar::render(frame, layout.help_bar, &state.mode, theme);

    // Modal overlay
    if let crate::app::state::AppMode::Modal(crate::app::state::ModalType::PortForwarding) =
        &state.mode
    {
        let host_name = data
            .hosts
            .get(state.selected_index)
            .map(|h| h.name.as_str())
            .unwrap_or("unknown");
        port_forward::render(
            frame,
            area,
            host_name,
            &state.pf_local_port,
            &state.pf_remote_host,
            &state.pf_remote_port,
            state.pf_focus_field,
            theme,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_data_default() {
        let data = RenderData {
            hosts: Vec::new(),
            row_data: Vec::new(),
            connection_counts: Vec::new(),
            last_used_strings: Vec::new(),
        };
        assert!(data.hosts.is_empty());
    }
}

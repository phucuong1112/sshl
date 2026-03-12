//! Argument parsing using clap.

use clap::{Parser, Subcommand};

/// sshl - SSH Lazy: A TUI-based SSH connection manager.
#[derive(Parser, Debug)]
#[command(name = "sshl", version, about, long_about = None)]
pub struct Cli {
    /// Use custom app config file (TOML)
    #[arg(long)]
    pub config: Option<String>,

    /// Use custom SSH config file (default: ~/.ssh/config)
    #[arg(long)]
    pub ssh_config: Option<String>,

    /// Override theme (tokyonight, catppuccin, gruvbox)
    #[arg(long)]
    pub theme: Option<String>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Gist sync operations
    Gist {
        #[command(subcommand)]
        action: GistAction,
    },
    /// Configuration management
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Database management
    Db {
        #[command(subcommand)]
        action: DbAction,
    },
}

#[derive(Subcommand, Debug)]
pub enum GistAction {
    /// Push local SSH config to GitHub Gist
    Push {
        /// Overwrite remote without confirmation
        #[arg(short, long)]
        force: bool,
        /// Commit message
        #[arg(short, long, default_value = "Update SSH config")]
        message: String,
    },
    /// Pull SSH config from GitHub Gist
    Pull {
        /// Overwrite local without confirmation
        #[arg(short, long)]
        force: bool,
        /// Create backup before overwriting
        #[arg(long)]
        backup: bool,
    },
    /// Show Gist sync status
    Status,
    /// Setup Gist authentication
    Auth,
}

#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// Validate config file
    Validate,
    /// Reset config to defaults
    Reset {
        /// Create backup before reset
        #[arg(long)]
        backup: bool,
        /// Skip confirmation prompt
        #[arg(short, long)]
        force: bool,
    },
    /// Show current config
    Show,
    /// Edit config in $EDITOR
    Edit,
}

#[derive(Subcommand, Debug)]
pub enum DbAction {
    /// Clear connection history
    ClearHistory {
        /// Skip confirmation
        #[arg(short, long)]
        force: bool,
    },
    /// Clear latency cache
    ClearCache,
    /// Show database statistics
    Stats,
    /// Vacuum database (optimize)
    Vacuum,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn test_parse_no_args() {
        let cli = Cli::parse_from(["sshl"]);
        assert!(cli.command.is_none());
        assert!(cli.config.is_none());
    }

    #[test]
    fn test_parse_with_config() {
        let cli = Cli::parse_from(["sshl", "--config", "/tmp/config.toml"]);
        assert_eq!(cli.config, Some("/tmp/config.toml".to_string()));
    }

    #[test]
    fn test_parse_ssh_config() {
        let cli = Cli::parse_from(["sshl", "--ssh-config", "/tmp/my_ssh_config"]);
        assert_eq!(cli.ssh_config, Some("/tmp/my_ssh_config".to_string()));
    }

    #[test]
    fn test_parse_no_ssh_config_default() {
        let cli = Cli::parse_from(["sshl"]);
        assert!(cli.ssh_config.is_none());
    }

    #[test]
    fn test_parse_theme() {
        let cli = Cli::parse_from(["sshl", "--theme", "gruvbox"]);
        assert_eq!(cli.theme, Some("gruvbox".to_string()));
    }

    #[test]
    fn test_parse_gist_push() {
        let cli = Cli::parse_from(["sshl", "gist", "push", "-f", "-m", "test"]);
        if let Some(Commands::Gist {
            action: GistAction::Push { force, message },
        }) = cli.command
        {
            assert!(force);
            assert_eq!(message, "test");
        } else {
            panic!("Expected Gist Push command");
        }
    }

    #[test]
    fn test_parse_gist_pull() {
        let cli = Cli::parse_from(["sshl", "gist", "pull", "--backup"]);
        if let Some(Commands::Gist {
            action: GistAction::Pull { force, backup },
        }) = cli.command
        {
            assert!(!force);
            assert!(backup);
        } else {
            panic!("Expected Gist Pull command");
        }
    }

    #[test]
    fn test_parse_config_validate() {
        let cli = Cli::parse_from(["sshl", "config", "validate"]);
        assert!(matches!(
            cli.command,
            Some(Commands::Config {
                action: ConfigAction::Validate
            })
        ));
    }

    #[test]
    fn test_parse_db_stats() {
        let cli = Cli::parse_from(["sshl", "db", "stats"]);
        assert!(matches!(
            cli.command,
            Some(Commands::Db {
                action: DbAction::Stats
            })
        ));
    }
}

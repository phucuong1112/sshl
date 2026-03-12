//! Application configuration loaded from ~/.config/sshl/config.toml.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::utils::error::{Result, SshlError};

/// Root application configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub general: GeneralConfig,
    pub preview: PreviewConfig,
    pub table: TableConfig,
    pub icons: IconsConfig,
    pub tags: HashMap<String, String>,
    pub theme: ThemeConfig,
    pub sorting: SortingConfig,
    pub gist: GistConfig,
    pub logging: LoggingConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            preview: PreviewConfig::default(),
            table: TableConfig::default(),
            icons: IconsConfig::default(),
            tags: default_tag_colors(),
            theme: ThemeConfig::default(),
            sorting: SortingConfig::default(),
            gist: GistConfig::default(),
            logging: LoggingConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GeneralConfig {
    pub editor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewConfig {
    pub max_width_percent: u16,
    pub max_width_columns: u16,
    pub min_width_columns: u16,
    pub auto_hide_threshold: u16,
    pub show_by_default: bool,
}

impl Default for PreviewConfig {
    fn default() -> Self {
        Self {
            max_width_percent: 40,
            max_width_columns: 250,
            min_width_columns: 40,
            auto_hide_threshold: 100,
            show_by_default: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TableConfig {
    pub show_name: bool,
    pub show_host: bool,
    pub show_user: bool,
    pub show_jump: bool,
    pub show_tags: bool,
    pub show_last_used: bool,
    pub width_name: u16,
    pub width_host: u16,
    pub width_user: u16,
    pub width_jump: u16,
    pub width_tags: u16,
    pub width_last_used: u16,
    pub max_visible_tags: usize,
}

impl Default for TableConfig {
    fn default() -> Self {
        Self {
            show_name: true,
            show_host: true,
            show_user: true,
            show_jump: true,
            show_tags: true,
            show_last_used: true,
            width_name: 25,
            width_host: 20,
            width_user: 12,
            width_jump: 8,
            width_tags: 0,
            width_last_used: 4,
            max_visible_tags: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct IconsConfig {
    pub success: String,
    pub error: String,
    pub warning: String,
    pub info: String,
    pub search: String,
    pub filter: String,
}

impl Default for IconsConfig {
    fn default() -> Self {
        Self {
            success: "\u{2713}".to_string(), // ✓
            error: "\u{2717}".to_string(),   // ✗
            warning: "\u{26A0}".to_string(), // ⚠
            info: "\u{2139}".to_string(),    // ℹ
            search: "\u{1F50D}".to_string(), // 🔍
            filter: "".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeConfig {
    pub preset: String,
    pub colors: ThemeColors,
    pub borders: BordersConfig,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            preset: "tokyonight".to_string(),
            colors: ThemeColors::default(),
            borders: BordersConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeColors {
    pub background: String,
    pub foreground: String,
    pub border: String,
    pub border_focused: String,
    pub table_header: String,
    pub table_selected: String,
    pub table_row_alt: String,
    pub search_bg: String,
    pub search_fg: String,
    pub search_border: String,
    pub search_match: String,
    pub preview_bg: String,
    pub preview_fg: String,
    pub preview_title: String,
    pub preview_key: String,
    pub preview_value: String,
    pub help_bg: String,
    pub help_fg: String,
    pub help_key: String,
    pub help_separator: String,
    pub modal_bg: String,
    pub modal_fg: String,
    pub modal_border: String,
    pub modal_title: String,
}

impl Default for ThemeColors {
    fn default() -> Self {
        // Tokyo Night defaults
        Self {
            background: "#1a1b26".to_string(),
            foreground: "#c0caf5".to_string(),
            border: "#565f89".to_string(),
            border_focused: "#7aa2f7".to_string(),
            table_header: "#7aa2f7".to_string(),
            table_selected: "#283457".to_string(),
            table_row_alt: "#16161e".to_string(),
            search_bg: "#1a1b26".to_string(),
            search_fg: "#c0caf5".to_string(),
            search_border: "#7aa2f7".to_string(),
            search_match: "#e0af68".to_string(),
            preview_bg: "#1a1b26".to_string(),
            preview_fg: "#c0caf5".to_string(),
            preview_title: "#7aa2f7".to_string(),
            preview_key: "#9ece6a".to_string(),
            preview_value: "#c0caf5".to_string(),
            help_bg: "#1a1b26".to_string(),
            help_fg: "#565f89".to_string(),
            help_key: "#7aa2f7".to_string(),
            help_separator: "#565f89".to_string(),
            modal_bg: "#1a1b26".to_string(),
            modal_fg: "#c0caf5".to_string(),
            modal_border: "#7aa2f7".to_string(),
            modal_title: "#7aa2f7".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BordersConfig {
    pub style: String,
}

impl Default for BordersConfig {
    fn default() -> Self {
        Self {
            style: "rounded".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SortingConfig {
    pub default: String,
    pub remember_last: bool,
}

impl Default for SortingConfig {
    fn default() -> Self {
        Self {
            default: "recent".to_string(),
            remember_last: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GistConfig {
    pub username: String,
    pub gist_id: String,
    pub filename: String,
    pub auto_pull: bool,
    pub confirm_pull: bool,
}

impl Default for GistConfig {
    fn default() -> Self {
        Self {
            username: String::new(),
            gist_id: String::new(),
            filename: "ssh_config".to_string(),
            auto_pull: false,
            confirm_pull: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LoggingConfig {
    pub level: String,
    pub file: String,
    pub max_size: u64,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            file: "~/.local/share/sshl/sshl.log".to_string(),
            max_size: 10,
        }
    }
}

fn default_tag_colors() -> HashMap<String, String> {
    let mut map = HashMap::new();
    map.insert("prod".to_string(), "#FF5555".to_string());
    map.insert("production".to_string(), "#FF5555".to_string());
    map.insert("staging".to_string(), "#F1FA8C".to_string());
    map.insert("stg".to_string(), "#F1FA8C".to_string());
    map.insert("dev".to_string(), "#50FA7B".to_string());
    map.insert("development".to_string(), "#50FA7B".to_string());
    map.insert("web".to_string(), "#8BE9FD".to_string());
    map.insert("db".to_string(), "#FFB86C".to_string());
    map.insert("database".to_string(), "#FFB86C".to_string());
    map.insert("jump".to_string(), "#BD93F9".to_string());
    map.insert("bastion".to_string(), "#BD93F9".to_string());
    map.insert("critical".to_string(), "#FF5555".to_string());
    map.insert("default".to_string(), "#F8F8F2".to_string());
    map
}

/// Get the config file path.
pub fn config_path() -> PathBuf {
    if let Ok(path) = std::env::var("SSHL_CONFIG") {
        return PathBuf::from(path);
    }
    // Use ~/.config/sshl/config.toml on all platforms (Linux and macOS)
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config")
        .join("sshl")
        .join("config.toml")
}

/// Get the database path.
pub fn database_path() -> PathBuf {
    if let Ok(path) = std::env::var("SSHL_DB") {
        return PathBuf::from(path);
    }
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("sshl")
        .join("sshl.db")
}

/// Get the SSH config path.
pub fn ssh_config_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".ssh")
        .join("config")
}

/// Load the application configuration from file.
pub fn load_config(path: &Path) -> Result<AppConfig> {
    if !path.exists() {
        return Ok(AppConfig::default());
    }
    let content = std::fs::read_to_string(path)?;
    let config: AppConfig =
        toml::from_str(&content).map_err(|e| SshlError::ConfigInvalid(e.to_string()))?;
    Ok(config)
}

/// Save the application configuration to file.
pub fn save_config(config: &AppConfig, path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let content =
        toml::to_string_pretty(config).map_err(|e| SshlError::ConfigInvalid(e.to_string()))?;
    std::fs::write(path, content)?;
    Ok(())
}

/// Validate the configuration and return errors.
pub fn validate_config(config: &AppConfig) -> Vec<String> {
    let mut errors = Vec::new();

    if config.preview.max_width_percent > 50 {
        errors.push("preview.max_width_percent should be <= 50".to_string());
    }
    if config.preview.max_width_percent < 10 {
        errors.push("preview.max_width_percent should be >= 10".to_string());
    }

    let valid_presets = ["tokyonight", "catppuccin", "gruvbox", "custom"];
    if !valid_presets.contains(&config.theme.preset.as_str()) {
        errors.push(format!(
            "theme.preset '{}' is not valid. Use one of: {:?}",
            config.theme.preset, valid_presets
        ));
    }

    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.theme.preset, "tokyonight");
        assert_eq!(config.preview.max_width_percent, 40);
    }

    #[test]
    fn test_load_nonexistent_config() {
        let config = load_config(Path::new("/nonexistent/path")).unwrap();
        assert_eq!(config.theme.preset, "tokyonight");
    }

    #[test]
    fn test_save_and_load_config() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");

        let mut config = AppConfig::default();
        config.theme.preset = "gruvbox".to_string();

        save_config(&config, &path).unwrap();
        let loaded = load_config(&path).unwrap();

        assert_eq!(loaded.theme.preset, "gruvbox");
    }

    #[test]
    fn test_validate_config_valid() {
        let config = AppConfig::default();
        let errors = validate_config(&config);
        assert!(errors.is_empty());
    }

    #[test]
    fn test_validate_config_invalid() {
        let mut config = AppConfig::default();
        config.preview.max_width_percent = 80;
        config.theme.preset = "invalid".to_string();

        let errors = validate_config(&config);
        assert_eq!(errors.len(), 2); // preview width + invalid theme
    }

    #[test]
    fn test_default_tag_colors() {
        let tags = default_tag_colors();
        assert_eq!(tags.get("prod"), Some(&"#FF5555".to_string()));
        assert_eq!(tags.get("dev"), Some(&"#50FA7B".to_string()));
        assert!(tags.contains_key("default"));
    }

    #[test]
    fn test_parse_toml_config() {
        let toml_str = r#"
[general]
editor = "nvim"

[theme]
preset = "catppuccin"
"#;
        let config: AppConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(config.general.editor, "nvim");
        assert_eq!(config.theme.preset, "catppuccin");
    }

    #[test]
    fn test_config_with_custom_tags() {
        let toml_str = "[tags]\nmyserver = \"#AABBCC\"\ncustom = \"#112233\"\n";
        let config: AppConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(config.tags.get("myserver"), Some(&"#AABBCC".to_string()));
    }
}

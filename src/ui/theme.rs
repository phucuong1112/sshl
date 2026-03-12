//! Theme system with preset themes and user customization.

use ratatui::style::Color;

use crate::app::config::ThemeColors;

/// Parsed theme with ratatui Color values.
#[derive(Debug, Clone)]
pub struct Theme {
    pub background: Color,
    pub foreground: Color,
    pub border: Color,
    pub border_focused: Color,
    pub table_header: Color,
    pub table_selected: Color,
    pub table_row_alt: Color,
    pub search_bg: Color,
    pub search_fg: Color,
    pub search_border: Color,
    pub search_match: Color,
    pub preview_bg: Color,
    pub preview_fg: Color,
    pub preview_title: Color,
    pub preview_key: Color,
    pub preview_value: Color,
    pub help_bg: Color,
    pub help_fg: Color,
    pub help_key: Color,
    pub help_separator: Color,
    pub modal_bg: Color,
    pub modal_fg: Color,
    pub modal_border: Color,
    pub modal_title: Color,
}

impl Theme {
    /// Create a theme from config colors.
    pub fn from_config(colors: &ThemeColors) -> Self {
        Self {
            background: parse_color(&colors.background),
            foreground: parse_color(&colors.foreground),
            border: parse_color(&colors.border),
            border_focused: parse_color(&colors.border_focused),
            table_header: parse_color(&colors.table_header),
            table_selected: parse_color(&colors.table_selected),
            table_row_alt: parse_color(&colors.table_row_alt),
            search_bg: parse_color(&colors.search_bg),
            search_fg: parse_color(&colors.search_fg),
            search_border: parse_color(&colors.search_border),
            search_match: parse_color(&colors.search_match),
            preview_bg: parse_color(&colors.preview_bg),
            preview_fg: parse_color(&colors.preview_fg),
            preview_title: parse_color(&colors.preview_title),
            preview_key: parse_color(&colors.preview_key),
            preview_value: parse_color(&colors.preview_value),
            help_bg: parse_color(&colors.help_bg),
            help_fg: parse_color(&colors.help_fg),
            help_key: parse_color(&colors.help_key),
            help_separator: parse_color(&colors.help_separator),
            modal_bg: parse_color(&colors.modal_bg),
            modal_fg: parse_color(&colors.modal_fg),
            modal_border: parse_color(&colors.modal_border),
            modal_title: parse_color(&colors.modal_title),
        }
    }

    /// Get the Tokyo Night preset theme.
    pub fn tokyonight() -> Self {
        Self::from_config(&ThemeColors::default())
    }

    /// Get the Catppuccin preset theme.
    pub fn catppuccin() -> Self {
        Self::from_config(&ThemeColors {
            background: "#1e1e2e".to_string(),
            foreground: "#cdd6f4".to_string(),
            border: "#585b70".to_string(),
            border_focused: "#89b4fa".to_string(),
            table_header: "#89b4fa".to_string(),
            table_selected: "#313244".to_string(),
            table_row_alt: "#181825".to_string(),
            search_bg: "#1e1e2e".to_string(),
            search_fg: "#cdd6f4".to_string(),
            search_border: "#89b4fa".to_string(),
            search_match: "#f9e2af".to_string(),
            preview_bg: "#1e1e2e".to_string(),
            preview_fg: "#cdd6f4".to_string(),
            preview_title: "#89b4fa".to_string(),
            preview_key: "#a6e3a1".to_string(),
            preview_value: "#cdd6f4".to_string(),
            help_bg: "#1e1e2e".to_string(),
            help_fg: "#585b70".to_string(),
            help_key: "#89b4fa".to_string(),
            help_separator: "#585b70".to_string(),
            modal_bg: "#1e1e2e".to_string(),
            modal_fg: "#cdd6f4".to_string(),
            modal_border: "#89b4fa".to_string(),
            modal_title: "#89b4fa".to_string(),
        })
    }

    /// Get the Gruvbox preset theme.
    pub fn gruvbox() -> Self {
        Self::from_config(&ThemeColors {
            background: "#282828".to_string(),
            foreground: "#ebdbb2".to_string(),
            border: "#504945".to_string(),
            border_focused: "#83a598".to_string(),
            table_header: "#83a598".to_string(),
            table_selected: "#3c3836".to_string(),
            table_row_alt: "#1d2021".to_string(),
            search_bg: "#282828".to_string(),
            search_fg: "#ebdbb2".to_string(),
            search_border: "#83a598".to_string(),
            search_match: "#fabd2f".to_string(),
            preview_bg: "#282828".to_string(),
            preview_fg: "#ebdbb2".to_string(),
            preview_title: "#83a598".to_string(),
            preview_key: "#b8bb26".to_string(),
            preview_value: "#ebdbb2".to_string(),
            help_bg: "#282828".to_string(),
            help_fg: "#504945".to_string(),
            help_key: "#83a598".to_string(),
            help_separator: "#504945".to_string(),
            modal_bg: "#282828".to_string(),
            modal_fg: "#ebdbb2".to_string(),
            modal_border: "#83a598".to_string(),
            modal_title: "#83a598".to_string(),
        })
    }

    /// Get a theme by preset name.
    pub fn from_preset(name: &str) -> Self {
        match name {
            "catppuccin" => Self::catppuccin(),
            "gruvbox" => Self::gruvbox(),
            _ => Self::tokyonight(),
        }
    }
}

/// Parse a hex color string (#RRGGBB) into a ratatui Color.
pub fn parse_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    if hex.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&hex[0..2], 16),
            u8::from_str_radix(&hex[2..4], 16),
            u8::from_str_radix(&hex[4..6], 16),
        ) {
            return Color::Rgb(r, g, b);
        }
    }
    // Try parsing as ANSI color number
    if let Ok(n) = hex.parse::<u8>() {
        return Color::Indexed(n);
    }
    Color::White
}

/// Parse a tag color from the config.
pub fn tag_color(tag: &str, tag_colors: &std::collections::HashMap<String, String>) -> Color {
    if let Some(color_str) = tag_colors.get(tag) {
        parse_color(color_str)
    } else if let Some(default_color) = tag_colors.get("default") {
        parse_color(default_color)
    } else {
        Color::White
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hex_color() {
        let color = parse_color("#FF5555");
        assert_eq!(color, Color::Rgb(255, 85, 85));
    }

    #[test]
    fn test_parse_hex_color_no_hash() {
        let color = parse_color("FF5555");
        assert_eq!(color, Color::Rgb(255, 85, 85));
    }

    #[test]
    fn test_parse_color_invalid() {
        let color = parse_color("invalid");
        assert_eq!(color, Color::White);
    }

    #[test]
    fn test_parse_ansi_color() {
        let color = parse_color("196");
        assert_eq!(color, Color::Indexed(196));
    }

    #[test]
    fn test_tokyonight_theme() {
        let theme = Theme::tokyonight();
        assert_eq!(theme.background, Color::Rgb(26, 27, 38));
    }

    #[test]
    fn test_catppuccin_theme() {
        let theme = Theme::catppuccin();
        assert_eq!(theme.background, Color::Rgb(30, 30, 46));
    }

    #[test]
    fn test_gruvbox_theme() {
        let theme = Theme::gruvbox();
        assert_eq!(theme.background, Color::Rgb(40, 40, 40));
    }

    #[test]
    fn test_from_preset() {
        let tn = Theme::from_preset("tokyonight");
        assert_eq!(tn.background, Color::Rgb(26, 27, 38));

        let cp = Theme::from_preset("catppuccin");
        assert_eq!(cp.background, Color::Rgb(30, 30, 46));

        let gb = Theme::from_preset("gruvbox");
        assert_eq!(gb.background, Color::Rgb(40, 40, 40));

        // Unknown falls back to tokyonight
        let unknown = Theme::from_preset("unknown");
        assert_eq!(unknown.background, Color::Rgb(26, 27, 38));
    }

    #[test]
    fn test_from_config() {
        let colors = ThemeColors::default();
        let theme = Theme::from_config(&colors);
        assert_eq!(theme.background, Color::Rgb(26, 27, 38));
    }

    #[test]
    fn test_tag_color() {
        let mut colors = std::collections::HashMap::new();
        colors.insert("prod".to_string(), "#FF5555".to_string());
        colors.insert("default".to_string(), "#FFFFFF".to_string());

        assert_eq!(tag_color("prod", &colors), Color::Rgb(255, 85, 85));
        assert_eq!(tag_color("unknown", &colors), Color::Rgb(255, 255, 255));
    }

    #[test]
    fn test_tag_color_no_default() {
        let colors = std::collections::HashMap::new();
        assert_eq!(tag_color("anything", &colors), Color::White);
    }

    #[test]
    fn test_theme_merge_user_override() {
        let mut colors = ThemeColors::default();
        colors.background = "#000000".to_string();
        let theme = Theme::from_config(&colors);
        assert_eq!(theme.background, Color::Rgb(0, 0, 0));
        // Other colors should still be defaults
        assert_eq!(theme.foreground, Color::Rgb(192, 202, 245));
    }
}

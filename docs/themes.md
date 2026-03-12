# Theme Customization Guide

## Built-in Presets

### Tokyo Night (default)
Dark blue-tinted theme inspired by VS Code Tokyo Night.

```toml
[theme]
preset = "tokyonight"
```

### Catppuccin
Warm pastel theme with smooth colors.

```toml
[theme]
preset = "catppuccin"
```

### Gruvbox
Retro-style warm theme with earthy tones.

```toml
[theme]
preset = "gruvbox"
```

## Custom Theme

Set `preset = "custom"` and define all colors:

```toml
[theme]
preset = "custom"

[theme.colors]
background = "#1e1e2e"
foreground = "#cdd6f4"
border = "#585b70"
border_focused = "#89b4fa"
table_header = "#89b4fa"
table_selected = "#313244"
table_row_alt = "#181825"
search_bg = "#1e1e2e"
search_fg = "#cdd6f4"
search_border = "#89b4fa"
search_match = "#f9e2af"
preview_bg = "#1e1e2e"
preview_fg = "#cdd6f4"
preview_title = "#89b4fa"
preview_key = "#a6e3a1"
preview_value = "#cdd6f4"
status_online = "#a6e3a1"
status_offline = "#f38ba8"
status_checking = "#f9e2af"
status_unknown = "#585b70"
help_bg = "#1e1e2e"
help_fg = "#585b70"
help_key = "#89b4fa"
help_separator = "#585b70"
modal_bg = "#1e1e2e"
modal_fg = "#cdd6f4"
modal_border = "#89b4fa"
modal_title = "#89b4fa"
```

## Overriding Preset Colors

You can use a preset and override specific colors:

```toml
[theme]
preset = "tokyonight"

[theme.colors]
status_online = "#00FF00"  # Override just this color
```

## Color Formats

- **Hex**: `#RRGGBB` (e.g., `#FF5555`)
- **ANSI 256**: Number `0`-`255` (e.g., `196`)

## Tag Colors

Configure colors per tag name:

```toml
[tags]
prod = "#FF5555"        # Red
production = "#FF5555"
staging = "#F1FA8C"     # Yellow
dev = "#50FA7B"         # Green
web = "#8BE9FD"         # Cyan
db = "#FFB86C"          # Orange
jump = "#BD93F9"        # Purple
critical = "#FF5555"    # Red
default = "#F8F8F2"     # White (fallback)
```

## Border Styles

```toml
[theme.borders]
style = "rounded"  # Options: "rounded", "sharp", "double", "thick"
```

## Status Icons

Customize Nerd Font icons:

```toml
[icons]
online = "●"
checking = "◐"
offline = "○"
not_checked = "-"
search = "🔍"
```

## Color Scheme Reference

### UI Element Colors
| Element | Config Key | Description |
|---------|-----------|-------------|
| Background | `background` | Main background |
| Foreground | `foreground` | Default text |
| Border | `border` | Unfocused borders |
| Border Focused | `border_focused` | Active panel border |

### Table Colors
| Element | Config Key | Description |
|---------|-----------|-------------|
| Header | `table_header` | Column headers |
| Selected | `table_selected` | Highlighted row bg |
| Alt Row | `table_row_alt` | Alternating row bg |

### Status Colors
| Element | Config Key | Description |
|---------|-----------|-------------|
| Online | `status_online` | Reachable host |
| Offline | `status_offline` | Unreachable host |
| Checking | `status_checking` | Ping in progress |
| Unknown | `status_unknown` | Not yet checked |

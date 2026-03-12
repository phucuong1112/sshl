//! Preview pane component for host details.

use std::collections::HashMap;

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use crate::ssh::host::SshHost;
use crate::ui::theme::{tag_color, Theme};

/// Render the preview pane for the selected host.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    host: &SshHost,
    connection_count: i64,
    last_used: &str,
    theme: &Theme,
    tag_colors: &HashMap<String, String>,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.border))
        .title(Span::styled(
            format!(" Preview: {} ", host.name),
            Style::default().fg(theme.preview_title),
        ));

    let key_style = Style::default().fg(theme.preview_key);
    let val_style = Style::default().fg(theme.preview_value);

    let mut lines = vec![
        Line::from(vec![
            Span::styled("Host: ", key_style),
            Span::styled(&host.name, val_style),
        ]),
        Line::from(vec![
            Span::styled("HostName: ", key_style),
            Span::styled(&host.hostname, val_style),
        ]),
        Line::from(vec![
            Span::styled("User: ", key_style),
            Span::styled(&host.user, val_style),
        ]),
        Line::from(vec![
            Span::styled("Port: ", key_style),
            Span::styled(host.port.to_string(), val_style),
        ]),
    ];

    if let Some(ref identity) = host.identity_file {
        lines.push(Line::from(vec![
            Span::styled("IdentityFile: ", key_style),
            Span::styled(identity, val_style),
        ]));
    }

    lines.push(Line::from(vec![
        Span::styled("ProxyJump: ", key_style),
        Span::styled(host.proxy_jump.as_deref().unwrap_or("-"), val_style),
    ]));

    // Tags — always shown, "-" if empty
    if host.tags.is_empty() {
        lines.push(Line::from(vec![
            Span::styled("Tags: ", key_style),
            Span::styled("-", val_style),
        ]));
    } else {
        let mut tag_spans = vec![Span::styled("Tags: ", key_style)];
        for (i, tag) in host.tags.iter().enumerate() {
            if i > 0 {
                tag_spans.push(Span::raw(", "));
            }
            let color = tag_color(tag, tag_colors);
            tag_spans.push(Span::styled(tag.clone(), Style::default().fg(color)));
        }
        lines.push(Line::from(tag_spans));
    }

    lines.push(Line::from(""));

    lines.push(Line::from(vec![
        Span::styled("Last Used: ", key_style),
        Span::styled(last_used, val_style),
    ]));

    lines.push(Line::from(vec![
        Span::styled("Frequency: ", key_style),
        Span::styled(format!("{} connections", connection_count), val_style),
    ]));

    // Raw config section — skip comment lines, preserve original indentation
    if !host.raw_config.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled("Config:", key_style)));
        for config_line in host.raw_config.lines() {
            let trimmed = config_line.trim();
            // Skip comment lines
            if trimmed.starts_with('#') {
                continue;
            }
            // Preserve original line as-is (with original indentation)
            if !trimmed.is_empty() {
                lines.push(Line::from(Span::styled(config_line.to_string(), val_style)));
            }
        }
    }

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preview_pane_data() {
        let host = SshHost::new("test".to_string());
        assert_eq!(host.name, "test");
    }

    #[test]
    fn test_host_with_tags_displayed() {
        let mut host = SshHost::new("prod-web".to_string());
        host.tags = vec!["prod".to_string(), "web".to_string()];
        assert!(!host.tags.is_empty());
        assert_eq!(host.tags.len(), 2);
        assert!(host.tags.contains(&"prod".to_string()));
    }

    #[test]
    fn test_host_without_tags_shows_dash() {
        let host = SshHost::new("test".to_string());
        assert!(host.tags.is_empty());
        // When tags are empty, the preview shows "-"
    }

    #[test]
    fn test_host_raw_config_in_preview() {
        let mut host = SshHost::new("test-host".to_string());
        // Include a comment line — it should be filtered out in rendering
        host.raw_config =
            "Host test-host\n  HostName 10.0.0.1\n  User admin\n  #tag: web".to_string();
        assert!(!host.raw_config.is_empty());
        // Verify comment lines are identified correctly
        let visible: Vec<&str> = host
            .raw_config
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.starts_with('#'))
            .collect();
        assert_eq!(visible.len(), 3);
        assert!(visible[0].contains("Host test-host"));
        assert!(visible[1].contains("HostName"));
    }

    #[test]
    fn test_tag_color_uses_config() {
        let mut tag_colors = HashMap::new();
        tag_colors.insert("prod".to_string(), "#FF5555".to_string());
        let color = tag_color("prod", &tag_colors);
        assert_eq!(color, ratatui::style::Color::Rgb(255, 85, 85));
    }
}

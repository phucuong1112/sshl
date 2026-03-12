//! Port forwarding modal dialog.

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use ratatui::Frame;

use crate::ui::layout::modal_area;
use crate::ui::theme::Theme;

/// Render the port forwarding modal.
#[allow(clippy::too_many_arguments)]
pub fn render(
    frame: &mut Frame,
    area: Rect,
    host_name: &str,
    local_port: &str,
    remote_host: &str,
    remote_port: &str,
    focus_field: usize,
    theme: &Theme,
) {
    let modal = modal_area(area, 45, 14);

    // Clear the background
    frame.render_widget(Clear, modal);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.modal_border))
        .title(Span::styled(
            format!(" Port Forwarding: {} ", host_name),
            Style::default().fg(theme.modal_title),
        ));

    let key_style = Style::default().fg(theme.preview_key);
    let val_style = Style::default().fg(theme.modal_fg);
    let focused_style = Style::default()
        .fg(theme.modal_fg)
        .add_modifier(Modifier::UNDERLINED);

    let lines = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  Local Port:  [", key_style),
            Span::styled(
                format!("{:<16}", local_port),
                if focus_field == 0 {
                    focused_style
                } else {
                    val_style
                },
            ),
            Span::styled("]", key_style),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Remote Host: [", key_style),
            Span::styled(
                format!("{:<16}", remote_host),
                if focus_field == 1 {
                    focused_style
                } else {
                    val_style
                },
            ),
            Span::styled("]", key_style),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Remote Port: [", key_style),
            Span::styled(
                format!("{:<16}", remote_port),
                if focus_field == 2 {
                    focused_style
                } else {
                    val_style
                },
            ),
            Span::styled("]", key_style),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("     "),
            Span::styled("[Cancel]", Style::default().fg(theme.help_fg)),
            Span::raw("        "),
            Span::styled(
                "[Connect]",
                Style::default()
                    .fg(theme.help_key)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ];

    let paragraph = Paragraph::new(lines).block(block);
    frame.render_widget(paragraph, modal);
}

/// Validate port forwarding fields.
pub fn validate_port_forward(
    local_port: &str,
    remote_host: &str,
    remote_port: &str,
) -> std::result::Result<(u16, String, u16), String> {
    let lp: u16 = local_port
        .parse()
        .map_err(|_| "Invalid local port number".to_string())?;
    if lp == 0 {
        return Err("Local port must be > 0".to_string());
    }

    if remote_host.trim().is_empty() {
        return Err("Remote host cannot be empty".to_string());
    }

    let rp: u16 = remote_port
        .parse()
        .map_err(|_| "Invalid remote port number".to_string())?;
    if rp == 0 {
        return Err("Remote port must be > 0".to_string());
    }

    Ok((lp, remote_host.trim().to_string(), rp))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_valid() {
        let result = validate_port_forward("8080", "localhost", "3000");
        assert!(result.is_ok());
        let (lp, rh, rp) = result.unwrap();
        assert_eq!(lp, 8080);
        assert_eq!(rh, "localhost");
        assert_eq!(rp, 3000);
    }

    #[test]
    fn test_validate_invalid_local_port() {
        let result = validate_port_forward("abc", "localhost", "3000");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_zero_port() {
        let result = validate_port_forward("0", "localhost", "3000");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_empty_host() {
        let result = validate_port_forward("8080", "", "3000");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_invalid_remote_port() {
        let result = validate_port_forward("8080", "localhost", "xyz");
        assert!(result.is_err());
    }
}

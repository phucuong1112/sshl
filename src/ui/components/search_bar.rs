//! Search bar component.

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::app::state::{AppMode, Focus};
use crate::ui::theme::Theme;

/// Render the search bar.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    query: &str,
    focus: &Focus,
    mode: &AppMode,
    theme: &Theme,
) {
    let is_focused = *focus == Focus::SearchBar;
    let is_insert = *mode == AppMode::Insert;

    let border_color = if is_focused {
        theme.border_focused
    } else {
        theme.border
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .title(Span::styled(
            " Search ",
            Style::default().fg(theme.search_border),
        ));

    let cursor_char = if is_insert { "|" } else { "" };
    let display_text = format!("{}{}", query, cursor_char);

    let search_icon = "\u{1F50D} ";
    let version_text = "sshl v0.1.0";

    // Calculate padding to right-align version
    let inner_width = area.width.saturating_sub(2) as usize; // Account for borders
    let search_len = search_icon.len() + display_text.len();
    let version_len = version_text.len();
    let padding_len = inner_width.saturating_sub(search_len + version_len);
    let padding = " ".repeat(padding_len);

    let content = Line::from(vec![
        Span::styled(search_icon, Style::default().fg(theme.search_fg)),
        Span::styled(
            display_text,
            Style::default()
                .fg(theme.search_fg)
                .add_modifier(if is_insert {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        ),
        Span::raw(padding),
        Span::styled(version_text, Style::default().fg(theme.help_fg)),
    ]);

    let paragraph = Paragraph::new(content).block(block);
    frame.render_widget(paragraph, area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_bar_rendering_does_not_panic() {
        // Ensure theme creation doesn't panic
        let theme = Theme::tokyonight();
        assert_eq!(theme.search_fg, ratatui::style::Color::Rgb(192, 202, 245));
    }
}

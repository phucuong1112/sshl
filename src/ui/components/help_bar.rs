//! Context-aware help bar component.

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::app::state::{AppMode, PendingKey};
use crate::ui::theme::Theme;

/// Render the help bar based on the current mode.
pub fn render(frame: &mut Frame, area: Rect, mode: &AppMode, theme: &Theme) {
    let spans = match mode {
        AppMode::Normal => normal_help(theme),
        AppMode::Insert => insert_help(theme),
        AppMode::Pending(PendingKey::Yank) => yank_help(theme),
        AppMode::Pending(PendingKey::Sort) => sort_help(theme),
        AppMode::Modal(_) => modal_help(theme),
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.border));

    let paragraph = Paragraph::new(Line::from(spans)).block(block);
    frame.render_widget(paragraph, area);
}

fn key_span<'a>(key: &'a str, theme: &Theme) -> Span<'a> {
    Span::styled(key, Style::default().fg(theme.help_key))
}

fn desc_span<'a>(desc: &'a str, theme: &Theme) -> Span<'a> {
    Span::styled(desc, Style::default().fg(theme.help_fg))
}

fn sep_span<'a>(theme: &Theme) -> Span<'a> {
    Span::styled(" | ", Style::default().fg(theme.help_separator))
}

fn normal_help<'a>(theme: &Theme) -> Vec<Span<'a>> {
    vec![
        key_span("1", theme),
        desc_span(":Search ", theme),
        key_span("2", theme),
        desc_span(":Table", theme),
        sep_span(theme),
        key_span("j/k", theme),
        desc_span(":Nav ", theme),
        key_span("Enter", theme),
        desc_span(":Connect ", theme),
        key_span("f", theme),
        desc_span(":Forward ", theme),
        key_span("y", theme),
        desc_span(":Yank ", theme),
        key_span(",", theme),
        desc_span(":Sort", theme),
        sep_span(theme),
        key_span("p", theme),
        desc_span(":Preview ", theme),
        key_span("q", theme),
        desc_span(":Quit", theme),
    ]
}

fn insert_help<'a>(theme: &Theme) -> Vec<Span<'a>> {
    vec![
        desc_span("Type to search", theme),
        sep_span(theme),
        key_span("Esc", theme),
        desc_span(":Exit search", theme),
    ]
}

fn yank_help<'a>(theme: &Theme) -> Vec<Span<'a>> {
    vec![
        key_span("yy", theme),
        desc_span(":Hostname  ", theme),
        key_span("yh", theme),
        desc_span(":Host(IP)  ", theme),
        key_span("ys", theme),
        desc_span(":SSH cmd  ", theme),
        key_span("yf", theme),
        desc_span(":Forward  ", theme),
        key_span("Esc", theme),
        desc_span(":Cancel", theme),
    ]
}

fn sort_help<'a>(theme: &Theme) -> Vec<Span<'a>> {
    vec![
        key_span("m", theme),
        desc_span(":Recent  ", theme),
        key_span("M", theme),
        desc_span(":Recent(rev)  ", theme),
        key_span("a", theme),
        desc_span(":Alphabetical  ", theme),
        key_span("A", theme),
        desc_span(":Alphabetical(rev)", theme),
        Span::raw("\n"),
        key_span("f", theme),
        desc_span(":Frequency  ", theme),
        key_span("F", theme),
        desc_span(":Frequency(rev)  ", theme),
        key_span("Esc", theme),
        desc_span(":Cancel", theme),
    ]
}

fn modal_help<'a>(theme: &Theme) -> Vec<Span<'a>> {
    vec![
        key_span("Tab", theme),
        desc_span(":Next field  ", theme),
        key_span("Enter", theme),
        desc_span(":Confirm  ", theme),
        key_span("Esc", theme),
        desc_span(":Cancel", theme),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normal_help_spans() {
        let theme = Theme::tokyonight();
        let spans = normal_help(&theme);
        assert!(!spans.is_empty());
    }

    #[test]
    fn test_yank_help_spans() {
        let theme = Theme::tokyonight();
        let spans = yank_help(&theme);
        assert!(!spans.is_empty());
    }

    #[test]
    fn test_sort_help_spans() {
        let theme = Theme::tokyonight();
        let spans = sort_help(&theme);
        assert!(!spans.is_empty());
    }
}

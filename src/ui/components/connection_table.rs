//! Connection table component.

use ratatui::layout::Rect;
use ratatui::layout::{Alignment, Constraint};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Span, Text};
use ratatui::widgets::{Block, Borders, Cell, Row, Table, TableState};
use ratatui::Frame;

use crate::app::state::SortOrder;
use crate::ssh::host::SshHost;
use crate::ui::theme::Theme;

/// Data needed to render a single table row.
pub struct RowData {
    pub last_used: String,
    pub connection_count: i64,
}

impl Default for RowData {
    fn default() -> Self {
        Self {
            last_used: "-".to_string(),
            connection_count: 0,
        }
    }
}

/// Format a relative time string from a Unix timestamp.
pub fn format_relative_time(timestamp: i64) -> String {
    let now = chrono::Utc::now().timestamp();
    let diff = now - timestamp;

    if diff < 60 {
        "now".to_string()
    } else if diff < 3600 {
        format!("{}m", diff / 60)
    } else if diff < 86400 {
        format!("{}h", diff / 3600)
    } else if diff < 2_592_000 {
        format!("{}d", diff / 86400)
    } else {
        format!("{}mo", diff / 2_592_000)
    }
}

/// Format tags for display, truncating if needed.
pub fn format_tags(tags: &[String], max_visible: usize) -> String {
    if tags.is_empty() {
        return String::new();
    }
    let visible: Vec<String> = tags
        .iter()
        .take(max_visible)
        .map(|t| format!("[{}]", t))
        .collect();
    let extra = if tags.len() > max_visible {
        format!(" +{}", tags.len() - max_visible)
    } else {
        String::new()
    };
    format!("{}{}", visible.join(" "), extra)
}

/// Sort indicator arrow for column header.
pub fn sort_indicator(order: &SortOrder) -> &'static str {
    match order {
        SortOrder::Recent | SortOrder::Alphabetical | SortOrder::Frequency => " \u{25BC}",
        SortOrder::RecentReverse | SortOrder::AlphabeticalReverse | SortOrder::FrequencyReverse => {
            " \u{25B2}"
        }
    }
}

/// Render the connection table.
#[allow(clippy::too_many_arguments)]
pub fn render(
    frame: &mut Frame,
    area: Rect,
    hosts: &[SshHost],
    row_data: &[RowData],
    selected: usize,
    sort_order: &SortOrder,
    theme: &Theme,
) {
    let name_header = format!(
        "NAME{}",
        if matches!(
            sort_order,
            SortOrder::Alphabetical | SortOrder::AlphabeticalReverse
        ) {
            sort_indicator(sort_order)
        } else {
            ""
        }
    );
    let la_header = format!(
        "LA{}",
        if matches!(sort_order, SortOrder::Recent | SortOrder::RecentReverse) {
            sort_indicator(sort_order)
        } else {
            ""
        }
    );
    let header_cells = [&name_header, "HOST", "USER", &la_header];

    let header = Row::new(header_cells.iter().enumerate().map(|(idx, h)| {
        if idx == header_cells.len() - 1 {
            // Right-align the LA column header
            Cell::from(
                Text::from(Span::styled(*h, Style::default().fg(theme.table_header)))
                    .alignment(Alignment::Right),
            )
        } else {
            Cell::from(Span::styled(*h, Style::default().fg(theme.table_header)))
        }
    }))
    .height(1);

    let rows: Vec<Row> = hosts
        .iter()
        .enumerate()
        .map(|(i, host)| {
            let default_rd = RowData::default();
            let rd = row_data.get(i).unwrap_or(&default_rd);

            let cells = vec![
                Cell::from(host.name.clone()),
                Cell::from(if host.hostname.len() > 20 {
                    format!("{}...", &host.hostname[..17])
                } else {
                    host.hostname.clone()
                }),
                Cell::from(if host.user.len() > 12 {
                    format!("{}...", &host.user[..9])
                } else {
                    host.user.clone()
                }),
                Cell::from(Text::from(rd.last_used.clone()).alignment(Alignment::Right)),
            ];

            Row::new(cells).style(Style::default())
        })
        .collect();

    let widths = [
        Constraint::Min(20),
        Constraint::Length(20),
        Constraint::Length(12),
        Constraint::Length(20),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border_focused)),
        )
        .highlight_style(
            Style::default()
                .bg(theme.table_selected)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("► ");

    let mut state = TableState::default();
    state.select(Some(selected));
    frame.render_stateful_widget(table, area, &mut state);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_relative_time() {
        let now = chrono::Utc::now().timestamp();
        assert_eq!(format_relative_time(now), "now");
        assert_eq!(format_relative_time(now - 120), "2m");
        assert_eq!(format_relative_time(now - 7200), "2h");
        assert_eq!(format_relative_time(now - 172800), "2d");
    }

    #[test]
    fn test_format_tags() {
        assert_eq!(format_tags(&[], 3), "");
        assert_eq!(
            format_tags(&["prod".to_string(), "web".to_string()], 3),
            "[prod] [web]"
        );
        assert_eq!(
            format_tags(
                &[
                    "prod".to_string(),
                    "web".to_string(),
                    "critical".to_string(),
                    "extra".to_string()
                ],
                2
            ),
            "[prod] [web] +2"
        );
    }

    #[test]
    fn test_sort_indicator() {
        assert_eq!(sort_indicator(&SortOrder::Recent), " \u{25BC}");
        assert_eq!(sort_indicator(&SortOrder::RecentReverse), " \u{25B2}");
    }

    #[test]
    fn test_row_data_default() {
        let rd = RowData::default();
        assert_eq!(rd.last_used, "-");
        assert_eq!(rd.connection_count, 0);
    }
}

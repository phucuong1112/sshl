//! TUI layout definition.

use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// Main layout areas for the TUI.
pub struct AppLayout {
    pub search_bar: Rect,
    pub main_area: Rect,
    pub table_area: Rect,
    pub preview_area: Option<Rect>,
    pub help_bar: Rect,
}

/// Calculate the main application layout.
pub fn calculate_layout(area: Rect, show_preview: bool, preview_width_percent: u16) -> AppLayout {
    // Vertical split: search bar | main area | help bar
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Search bar
            Constraint::Min(5),    // Main content
            Constraint::Length(3), // Help bar
        ])
        .split(area);

    let search_bar = vertical[0];
    let main_area = vertical[1];
    let help_bar = vertical[2];

    let (table_area, preview_area) = if show_preview && area.width >= 100 {
        let pct = preview_width_percent.clamp(10, 50);
        let horizontal = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(100 - pct),
                Constraint::Percentage(pct),
            ])
            .split(main_area);
        (horizontal[0], Some(horizontal[1]))
    } else {
        (main_area, None)
    };

    AppLayout {
        search_bar,
        main_area,
        table_area,
        preview_area,
        help_bar,
    }
}

/// Calculate the modal area centered in the screen.
pub fn modal_area(area: Rect, width: u16, height: u16) -> Rect {
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    let y = area.y + (area.height.saturating_sub(height)) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_layout_with_preview() {
        let area = Rect::new(0, 0, 120, 40);
        let layout = calculate_layout(area, true, 40);
        assert!(layout.preview_area.is_some());
        assert_eq!(layout.search_bar.height, 3);
        assert_eq!(layout.help_bar.height, 3);
    }

    #[test]
    fn test_calculate_layout_without_preview() {
        let area = Rect::new(0, 0, 120, 40);
        let layout = calculate_layout(area, false, 40);
        assert!(layout.preview_area.is_none());
    }

    #[test]
    fn test_calculate_layout_small_terminal() {
        let area = Rect::new(0, 0, 80, 24);
        let layout = calculate_layout(area, true, 40);
        // Terminal < 100 columns, preview should be hidden
        assert!(layout.preview_area.is_none());
    }

    #[test]
    fn test_modal_area_centered() {
        let area = Rect::new(0, 0, 100, 40);
        let modal = modal_area(area, 40, 10);
        assert_eq!(modal.x, 30);
        assert_eq!(modal.y, 15);
        assert_eq!(modal.width, 40);
        assert_eq!(modal.height, 10);
    }

    #[test]
    fn test_modal_area_clamped() {
        let area = Rect::new(0, 0, 30, 10);
        let modal = modal_area(area, 40, 20);
        assert_eq!(modal.width, 30);
        assert_eq!(modal.height, 10);
    }
}

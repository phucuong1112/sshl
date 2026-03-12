//! AppMode enum and state transitions.

use std::time::Instant;

/// Represents the current application mode.
#[derive(Debug, Clone, PartialEq)]
pub enum AppMode {
    Normal,
    Insert,
    Modal(ModalType),
    Pending(PendingKey),
}

/// Types of modal dialogs.
#[derive(Debug, Clone, PartialEq)]
pub enum ModalType {
    PortForwarding,
}

/// Pending key states for WhichKey-style multi-key bindings.
#[derive(Debug, Clone, PartialEq)]
pub enum PendingKey {
    Yank,
    Sort,
}

/// Sort order for the connection table.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum SortOrder {
    #[default]
    Recent,
    RecentReverse,
    Alphabetical,
    AlphabeticalReverse,
    Frequency,
    FrequencyReverse,
}

/// Focus target for the UI.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Focus {
    SearchBar,
    #[default]
    Table,
}

/// The main application state.
pub struct AppState {
    pub mode: AppMode,
    pub focus: Focus,
    pub sort_order: SortOrder,
    pub selected_index: usize,
    pub search_query: String,
    pub scroll_offset: usize,
    pub pending_since: Option<Instant>,
    pub should_quit: bool,
    pub notification: Option<String>,
    pub notification_time: Option<Instant>,

    // Double-Esc tracking
    pub last_esc_time: Option<Instant>,

    // Preview pane visibility
    pub show_preview: bool,

    // Port forwarding modal fields
    pub pf_local_port: String,
    pub pf_remote_host: String,
    pub pf_remote_port: String,
    pub pf_focus_field: usize,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        Self {
            mode: AppMode::Normal,
            focus: Focus::Table,
            sort_order: SortOrder::default(),
            selected_index: 0,
            search_query: String::new(),
            scroll_offset: 0,
            pending_since: None,
            should_quit: false,
            notification: None,
            notification_time: None,
            last_esc_time: None,
            show_preview: true,
            pf_local_port: String::new(),
            pf_remote_host: "localhost".to_string(),
            pf_remote_port: String::new(),
            pf_focus_field: 0,
        }
    }

    /// Transition to Normal mode.
    pub fn to_normal(&mut self) {
        self.mode = AppMode::Normal;
        self.pending_since = None;
    }

    /// Transition to Insert mode.
    pub fn to_insert(&mut self) {
        self.mode = AppMode::Insert;
        self.focus = Focus::SearchBar;
    }

    /// Transition to a Pending key mode.
    pub fn to_pending(&mut self, key: PendingKey) {
        self.mode = AppMode::Pending(key);
        self.pending_since = Some(Instant::now());
    }

    /// Transition to a Modal mode.
    pub fn to_modal(&mut self, modal: ModalType) {
        self.mode = AppMode::Modal(modal);
        self.pending_since = None;
    }

    /// Check if pending mode has timed out (3 seconds).
    pub fn check_pending_timeout(&mut self) {
        if let Some(since) = self.pending_since {
            if since.elapsed().as_secs() >= 3 {
                self.to_normal();
            }
        }
    }

    /// Set a notification message.
    pub fn set_notification(&mut self, msg: String) {
        self.notification = Some(msg);
        self.notification_time = Some(Instant::now());
    }

    /// Clear expired notifications (after 3 seconds).
    pub fn clear_expired_notification(&mut self) {
        if let Some(time) = self.notification_time {
            if time.elapsed().as_secs() >= 3 {
                self.notification = None;
                self.notification_time = None;
            }
        }
    }

    /// Move selection up.
    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    /// Move selection down with a max bound.
    pub fn move_down(&mut self, max: usize) {
        if max > 0 && self.selected_index < max - 1 {
            self.selected_index += 1;
        }
    }

    /// Reset port forwarding modal fields.
    pub fn reset_port_forward(&mut self) {
        self.pf_local_port.clear();
        self.pf_remote_host = "localhost".to_string();
        self.pf_remote_port.clear();
        self.pf_focus_field = 0;
    }

    /// Clamp selected_index to valid range when list size changes.
    pub fn clamp_selection(&mut self, total: usize) {
        if total == 0 || self.selected_index >= total {
            self.selected_index = 0;
        }
    }

    /// Toggle preview pane visibility.
    pub fn toggle_preview(&mut self) {
        self.show_preview = !self.show_preview;
    }

    /// Handle Esc key — returns true if should quit (double-Esc).
    pub fn handle_esc(&mut self) -> bool {
        if self.mode == AppMode::Normal {
            if let Some(last) = self.last_esc_time {
                if last.elapsed().as_millis() < 500 {
                    self.last_esc_time = None;
                    return true;
                }
            }
            self.last_esc_time = Some(Instant::now());
            false
        } else {
            self.to_normal();
            self.last_esc_time = None;
            false
        }
    }

    /// Get the visible range of hosts for viewport-aware operations.
    pub fn visible_range(&self, viewport_height: usize) -> (usize, usize) {
        let start = self.scroll_offset;
        let end = start + viewport_height;
        (start, end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state() {
        let state = AppState::new();
        assert_eq!(state.mode, AppMode::Normal);
        assert_eq!(state.focus, Focus::Table);
        assert_eq!(state.selected_index, 0);
        assert!(state.search_query.is_empty());
        assert!(!state.should_quit);
    }

    #[test]
    fn test_to_insert() {
        let mut state = AppState::new();
        state.to_insert();
        assert_eq!(state.mode, AppMode::Insert);
        assert_eq!(state.focus, Focus::SearchBar);
    }

    #[test]
    fn test_to_normal() {
        let mut state = AppState::new();
        state.to_insert();
        state.to_normal();
        assert_eq!(state.mode, AppMode::Normal);
    }

    #[test]
    fn test_to_pending() {
        let mut state = AppState::new();
        state.to_pending(PendingKey::Yank);
        assert_eq!(state.mode, AppMode::Pending(PendingKey::Yank));
        assert!(state.pending_since.is_some());
    }

    #[test]
    fn test_to_modal() {
        let mut state = AppState::new();
        state.to_modal(ModalType::PortForwarding);
        assert_eq!(state.mode, AppMode::Modal(ModalType::PortForwarding));
    }

    #[test]
    fn test_move_up() {
        let mut state = AppState::new();
        state.selected_index = 5;
        state.move_up();
        assert_eq!(state.selected_index, 4);
    }

    #[test]
    fn test_move_up_at_zero() {
        let mut state = AppState::new();
        state.move_up();
        assert_eq!(state.selected_index, 0);
    }

    #[test]
    fn test_move_down() {
        let mut state = AppState::new();
        state.move_down(10);
        assert_eq!(state.selected_index, 1);
    }

    #[test]
    fn test_move_down_at_max() {
        let mut state = AppState::new();
        state.selected_index = 9;
        state.move_down(10);
        assert_eq!(state.selected_index, 9);
    }

    #[test]
    fn test_notification() {
        let mut state = AppState::new();
        state.set_notification("Copied!".to_string());
        assert_eq!(state.notification, Some("Copied!".to_string()));
        assert!(state.notification_time.is_some());
    }

    #[test]
    fn test_reset_port_forward() {
        let mut state = AppState::new();
        state.pf_local_port = "8080".to_string();
        state.pf_remote_port = "3000".to_string();
        state.reset_port_forward();
        assert!(state.pf_local_port.is_empty());
        assert_eq!(state.pf_remote_host, "localhost");
        assert!(state.pf_remote_port.is_empty());
    }

    #[test]
    fn test_visible_range() {
        let mut state = AppState::new();
        state.scroll_offset = 5;
        let (start, end) = state.visible_range(20);
        assert_eq!(start, 5);
        assert_eq!(end, 25);
    }

    #[test]
    fn test_sort_order_default() {
        let order = SortOrder::default();
        assert_eq!(order, SortOrder::Recent);
    }

    #[test]
    fn test_focus_default() {
        let focus = Focus::default();
        assert_eq!(focus, Focus::Table);
    }

    #[test]
    fn test_mode_transitions_sequence() {
        let mut state = AppState::new();
        assert_eq!(state.mode, AppMode::Normal);

        state.to_insert();
        assert_eq!(state.mode, AppMode::Insert);

        state.to_normal();
        state.to_pending(PendingKey::Sort);
        assert_eq!(state.mode, AppMode::Pending(PendingKey::Sort));

        state.to_normal();
        state.to_modal(ModalType::PortForwarding);
        assert_eq!(state.mode, AppMode::Modal(ModalType::PortForwarding));

        state.to_normal();
        assert_eq!(state.mode, AppMode::Normal);
    }

    #[test]
    fn test_clamp_selection_within_range() {
        let mut state = AppState::new();
        state.selected_index = 3;
        state.clamp_selection(10);
        assert_eq!(state.selected_index, 3);
    }

    #[test]
    fn test_clamp_selection_exceeds_total() {
        let mut state = AppState::new();
        state.selected_index = 10;
        state.clamp_selection(5);
        assert_eq!(state.selected_index, 0);
    }

    #[test]
    fn test_clamp_selection_empty_list() {
        let mut state = AppState::new();
        state.selected_index = 5;
        state.clamp_selection(0);
        assert_eq!(state.selected_index, 0);
    }

    #[test]
    fn test_toggle_preview() {
        let mut state = AppState::new();
        assert!(state.show_preview);
        state.toggle_preview();
        assert!(!state.show_preview);
        state.toggle_preview();
        assert!(state.show_preview);
    }

    #[test]
    fn test_handle_esc_from_insert_returns_to_normal() {
        let mut state = AppState::new();
        state.to_insert();
        let should_quit = state.handle_esc();
        assert!(!should_quit);
        assert_eq!(state.mode, AppMode::Normal);
    }

    #[test]
    fn test_handle_esc_single_in_normal_does_not_quit() {
        let mut state = AppState::new();
        let should_quit = state.handle_esc();
        assert!(!should_quit);
        assert!(state.last_esc_time.is_some());
    }

    #[test]
    fn test_handle_esc_double_in_normal_quits() {
        let mut state = AppState::new();
        // First Esc
        state.handle_esc();
        // Second Esc immediately
        let should_quit = state.handle_esc();
        assert!(should_quit);
    }

    #[test]
    fn test_initial_show_preview() {
        let state = AppState::new();
        assert!(state.show_preview);
        assert!(state.last_esc_time.is_none());
    }
}

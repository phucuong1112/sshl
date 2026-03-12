//! UI state management integration tests.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use sshl::app::state::*;
use sshl::utils::keymap::{self, Action};

fn make_key(code: KeyCode) -> KeyEvent {
    KeyEvent {
        code,
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    }
}

#[test]
fn test_normal_to_insert_to_normal() {
    let mut state = AppState::new();
    assert_eq!(state.mode, AppMode::Normal);

    let action = keymap::map_normal_key(make_key(KeyCode::Char('/')));
    assert_eq!(action, Action::EnterInsert);
    state.to_insert();
    assert_eq!(state.mode, AppMode::Insert);
    assert_eq!(state.focus, Focus::SearchBar);

    state.to_normal();
    assert_eq!(state.mode, AppMode::Normal);
}

#[test]
fn test_navigation_keys() {
    let mut state = AppState::new();
    state.move_down(10);
    assert_eq!(state.selected_index, 1);
    state.move_down(10);
    assert_eq!(state.selected_index, 2);
    state.move_up();
    assert_eq!(state.selected_index, 1);
    state.move_up();
    assert_eq!(state.selected_index, 0);
    state.move_up();
    assert_eq!(state.selected_index, 0);
}

#[test]
fn test_yank_mode_flow() {
    let mut state = AppState::new();

    let action = keymap::map_normal_key(make_key(KeyCode::Char('y')));
    assert_eq!(action, Action::YankPrefix);
    state.to_pending(PendingKey::Yank);
    assert_eq!(state.mode, AppMode::Pending(PendingKey::Yank));

    let action = keymap::map_yank_key(make_key(KeyCode::Char('y')));
    assert_eq!(action, Action::YankHostname);
    state.to_normal();
    assert_eq!(state.mode, AppMode::Normal);
}

#[test]
fn test_sort_mode_flow() {
    let mut state = AppState::new();
    state.to_pending(PendingKey::Sort);
    assert_eq!(state.mode, AppMode::Pending(PendingKey::Sort));

    let action = keymap::map_sort_key(make_key(KeyCode::Char('a')));
    assert_eq!(action, Action::SortAlphabetical);
    state.to_normal();
}

#[test]
fn test_port_forward_modal_flow() {
    let mut state = AppState::new();
    state.reset_port_forward();
    state.to_modal(ModalType::PortForwarding);
    assert_eq!(state.mode, AppMode::Modal(ModalType::PortForwarding));
    assert_eq!(state.pf_remote_host, "localhost");

    state.to_normal();
    assert_eq!(state.mode, AppMode::Normal);
}

#[test]
fn test_focus_switching() {
    let mut state = AppState::new();
    assert_eq!(state.focus, Focus::Table);

    state.focus = Focus::SearchBar;
    state.to_insert();
    assert_eq!(state.focus, Focus::SearchBar);
    assert_eq!(state.mode, AppMode::Insert);

    state.to_normal();
    state.focus = Focus::Table;
    assert_eq!(state.focus, Focus::Table);
}

#[test]
fn test_pending_timeout() {
    let mut state = AppState::new();
    state.to_pending(PendingKey::Yank);
    state.check_pending_timeout();
    assert_eq!(state.mode, AppMode::Pending(PendingKey::Yank));
}

#[test]
fn test_double_esc_quit_in_normal() {
    let mut state = AppState::new();
    assert_eq!(state.mode, AppMode::Normal);

    // First Esc — records time, does not quit
    let quit = state.handle_esc();
    assert!(!quit);
    assert!(state.last_esc_time.is_some());

    // Second Esc immediately — should quit
    let quit = state.handle_esc();
    assert!(quit);
}

#[test]
fn test_single_esc_from_insert_does_not_quit() {
    let mut state = AppState::new();
    state.to_insert();
    assert_eq!(state.mode, AppMode::Insert);

    let quit = state.handle_esc();
    assert!(!quit);
    assert_eq!(state.mode, AppMode::Normal);
    assert!(state.last_esc_time.is_none());
}

#[test]
fn test_toggle_preview_key_action() {
    let action = keymap::map_normal_key(make_key(KeyCode::Char('p')));
    assert_eq!(action, Action::TogglePreview);
}

#[test]
fn test_toggle_preview_state() {
    let mut state = AppState::new();
    assert!(state.show_preview);
    state.toggle_preview();
    assert!(!state.show_preview);
    state.toggle_preview();
    assert!(state.show_preview);
}

#[test]
fn test_clamp_selection_on_search_shrink() {
    let mut state = AppState::new();
    // Simulate user navigated to index 8 out of 10
    state.selected_index = 8;
    // Search narrows results to 3 items
    state.clamp_selection(3);
    assert_eq!(state.selected_index, 0);
}

#[test]
fn test_clamp_selection_stays_when_valid() {
    let mut state = AppState::new();
    state.selected_index = 2;
    state.clamp_selection(10);
    assert_eq!(state.selected_index, 2);
}

#[test]
fn test_clamp_selection_empty_results() {
    let mut state = AppState::new();
    state.selected_index = 5;
    state.clamp_selection(0);
    assert_eq!(state.selected_index, 0);
}

#[test]
fn test_esc_clears_on_other_key() {
    let mut state = AppState::new();
    // First Esc
    state.handle_esc();
    assert!(state.last_esc_time.is_some());
    // Pressing another key should clear (simulated by setting None)
    state.last_esc_time = None;
    // Next Esc should NOT quit because tracker was cleared
    let quit = state.handle_esc();
    assert!(!quit);
}

//! UI state management integration tests.

use sshl::app::state::*;
use sshl::utils::keymap::{self, Action};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};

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

    // Press '/' to enter insert mode
    let action = keymap::map_normal_key(make_key(KeyCode::Char('/')));
    assert_eq!(action, Action::EnterInsert);
    state.to_insert();
    assert_eq!(state.mode, AppMode::Insert);
    assert_eq!(state.focus, Focus::SearchBar);

    // Press Esc to return to normal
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
    state.move_up(); // Should not go below 0
    assert_eq!(state.selected_index, 0);
}

#[test]
fn test_yank_mode_flow() {
    let mut state = AppState::new();

    // Press 'y' to enter yank pending mode
    let action = keymap::map_normal_key(make_key(KeyCode::Char('y')));
    assert_eq!(action, Action::YankPrefix);
    state.to_pending(PendingKey::Yank);
    assert_eq!(state.mode, AppMode::Pending(PendingKey::Yank));

    // Press 'y' to yank hostname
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
    // Timeout won't trigger immediately
    state.check_pending_timeout();
    assert_eq!(state.mode, AppMode::Pending(PendingKey::Yank));
}

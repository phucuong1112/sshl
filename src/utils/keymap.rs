//! Keybinding definitions for sshl.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Represents a keybinding action in the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    // Navigation
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,

    // Mode switching
    FocusSearch,
    FocusTable,
    EnterInsert,
    ExitMode,

    // Actions
    Connect,
    PortForward,
    YankPrefix,
    SortPrefix,
    Edit,

    // Yank sub-actions
    YankHostname,
    YankHost,
    YankCommand,
    YankForward,
    YankRaw,

    // Sort sub-actions
    SortRecent,
    SortRecentReverse,
    SortAlphabetical,
    SortAlphabeticalReverse,
    SortFrequency,
    SortFrequencyReverse,

    // Toggle
    TogglePreview,

    // Quit
    Quit,

    // No action
    None,
}

/// Maps a key event to an action in Normal mode.
pub fn map_normal_key(key: KeyEvent) -> Action {
    // Ctrl+j / Ctrl+k work in any mode for table navigation
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('j') => Action::MoveDown,
            KeyCode::Char('k') => Action::MoveUp,
            KeyCode::Char('c') => Action::Quit,
            _ => Action::None,
        };
    }
    match key.code {
        KeyCode::Char('k') | KeyCode::Up => Action::MoveUp,
        KeyCode::Char('j') | KeyCode::Down => Action::MoveDown,
        KeyCode::Char('h') | KeyCode::Left => Action::MoveLeft,
        KeyCode::Char('l') | KeyCode::Right => Action::MoveRight,
        KeyCode::Char('1') => Action::FocusSearch,
        KeyCode::Char('2') => Action::FocusTable,
        KeyCode::Char('/') | KeyCode::Char('i') => Action::EnterInsert,
        KeyCode::Esc => Action::ExitMode,
        KeyCode::Enter => Action::Connect,
        KeyCode::Char('f') => Action::PortForward,
        KeyCode::Char('y') => Action::YankPrefix,
        KeyCode::Char(',') => Action::SortPrefix,
        KeyCode::Char('e') => Action::Edit,
        KeyCode::Char('p') => Action::TogglePreview,
        KeyCode::Char('q') => Action::Quit,
        _ => Action::None,
    }
}

/// Maps a key event to an action in Insert (search/editor) mode.
/// Ctrl+j/Ctrl+k navigate the table without leaving insert mode.
pub fn map_insert_key(key: KeyEvent) -> Action {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('j') => Action::MoveDown,
            KeyCode::Char('k') => Action::MoveUp,
            _ => Action::None,
        };
    }
    Action::None
}

/// Maps a key event to an action in Yank pending mode.
pub fn map_yank_key(key: KeyEvent) -> Action {
    match key.code {
        KeyCode::Char('y') => Action::YankHostname,
        KeyCode::Char('h') => Action::YankHost,
        KeyCode::Char('s') => Action::YankCommand,
        KeyCode::Char('f') => Action::YankForward,
        KeyCode::Char('c') => Action::YankRaw,
        KeyCode::Esc => Action::ExitMode,
        _ => Action::None,
    }
}

/// Maps a key event to an action in Sort pending mode.
pub fn map_sort_key(key: KeyEvent) -> Action {
    match key.code {
        KeyCode::Char('m') => Action::SortRecent,
        KeyCode::Char('M') => Action::SortRecentReverse,
        KeyCode::Char('a') => Action::SortAlphabetical,
        KeyCode::Char('A') => Action::SortAlphabeticalReverse,
        KeyCode::Char('f') => Action::SortFrequency,
        KeyCode::Char('F') => Action::SortFrequencyReverse,
        KeyCode::Esc => Action::ExitMode,
        _ => Action::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};

    fn make_key(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        }
    }

    fn make_key_ctrl(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::CONTROL,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        }
    }

    #[test]
    fn test_normal_navigation() {
        assert_eq!(
            map_normal_key(make_key(KeyCode::Char('j'))),
            Action::MoveDown
        );
        assert_eq!(map_normal_key(make_key(KeyCode::Char('k'))), Action::MoveUp);
        assert_eq!(map_normal_key(make_key(KeyCode::Up)), Action::MoveUp);
        assert_eq!(map_normal_key(make_key(KeyCode::Down)), Action::MoveDown);
    }

    #[test]
    fn test_normal_actions() {
        assert_eq!(map_normal_key(make_key(KeyCode::Enter)), Action::Connect);
        assert_eq!(
            map_normal_key(make_key(KeyCode::Char('f'))),
            Action::PortForward
        );
        assert_eq!(
            map_normal_key(make_key(KeyCode::Char('y'))),
            Action::YankPrefix
        );
        assert_eq!(
            map_normal_key(make_key(KeyCode::Char(','))),
            Action::SortPrefix
        );
        assert_eq!(map_normal_key(make_key(KeyCode::Char('q'))), Action::Quit);
    }

    #[test]
    fn test_ctrl_c_quit() {
        assert_eq!(
            map_normal_key(make_key_ctrl(KeyCode::Char('c'))),
            Action::Quit
        );
    }

    #[test]
    fn test_yank_keys() {
        assert_eq!(
            map_yank_key(make_key(KeyCode::Char('y'))),
            Action::YankHostname
        );
        assert_eq!(map_yank_key(make_key(KeyCode::Char('h'))), Action::YankHost);
        assert_eq!(
            map_yank_key(make_key(KeyCode::Char('s'))),
            Action::YankCommand
        );
        assert_eq!(
            map_yank_key(make_key(KeyCode::Char('f'))),
            Action::YankForward
        );
        assert_eq!(map_yank_key(make_key(KeyCode::Esc)), Action::ExitMode);
    }

    #[test]
    fn test_sort_keys() {
        assert_eq!(
            map_sort_key(make_key(KeyCode::Char('m'))),
            Action::SortRecent
        );
        assert_eq!(
            map_sort_key(make_key(KeyCode::Char('M'))),
            Action::SortRecentReverse
        );
        assert_eq!(
            map_sort_key(make_key(KeyCode::Char('a'))),
            Action::SortAlphabetical
        );
        assert_eq!(
            map_sort_key(make_key(KeyCode::Char('f'))),
            Action::SortFrequency
        );
    }

    #[test]
    fn test_toggle_preview_key() {
        assert_eq!(
            map_normal_key(make_key(KeyCode::Char('p'))),
            Action::TogglePreview
        );
    }

    #[test]
    fn test_ctrl_j_k_normal_mode() {
        assert_eq!(
            map_normal_key(make_key_ctrl(KeyCode::Char('j'))),
            Action::MoveDown
        );
        assert_eq!(
            map_normal_key(make_key_ctrl(KeyCode::Char('k'))),
            Action::MoveUp
        );
    }

    #[test]
    fn test_insert_mode_ctrl_j_k() {
        assert_eq!(
            map_insert_key(make_key_ctrl(KeyCode::Char('j'))),
            Action::MoveDown
        );
        assert_eq!(
            map_insert_key(make_key_ctrl(KeyCode::Char('k'))),
            Action::MoveUp
        );
    }

    #[test]
    fn test_insert_mode_normal_keys_ignored() {
        assert_eq!(map_insert_key(make_key(KeyCode::Char('a'))), Action::None);
        assert_eq!(map_insert_key(make_key(KeyCode::Char('j'))), Action::None);
    }

    #[test]
    fn test_edit_key() {
        assert_eq!(map_normal_key(make_key(KeyCode::Char('e'))), Action::Edit);
    }

    #[test]
    fn test_unknown_keys() {
        assert_eq!(map_normal_key(make_key(KeyCode::Char('z'))), Action::None);
        assert_eq!(map_yank_key(make_key(KeyCode::Char('z'))), Action::None);
        assert_eq!(map_sort_key(make_key(KeyCode::Char('z'))), Action::None);
    }
}

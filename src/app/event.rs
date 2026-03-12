//! Event handling for the application.

use crossterm::event::{self, Event, KeyEvent, KeyEventKind};
use std::time::Duration;

use crate::utils::error::{Result, SshlError};

/// Poll for a terminal event with a timeout.
pub fn poll_event(timeout: Duration) -> Result<Option<Event>> {
    if event::poll(timeout).map_err(|e| SshlError::Terminal(e.to_string()))? {
        let evt = event::read().map_err(|e| SshlError::Terminal(e.to_string()))?;
        Ok(Some(evt))
    } else {
        Ok(None)
    }
}

/// Extract a key press event (ignoring key release and repeat).
pub fn extract_key_press(event: &Event) -> Option<KeyEvent> {
    if let Event::Key(key) = event {
        if key.kind == KeyEventKind::Press {
            return Some(*key);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};

    #[test]
    fn test_extract_key_press() {
        let press = Event::Key(KeyEvent {
            code: KeyCode::Char('j'),
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        });
        assert!(extract_key_press(&press).is_some());
    }

    #[test]
    fn test_extract_key_release_ignored() {
        let release = Event::Key(KeyEvent {
            code: KeyCode::Char('j'),
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Release,
            state: KeyEventState::NONE,
        });
        assert!(extract_key_press(&release).is_none());
    }

    #[test]
    fn test_extract_non_key_event() {
        let resize = Event::Resize(80, 24);
        assert!(extract_key_press(&resize).is_none());
    }
}

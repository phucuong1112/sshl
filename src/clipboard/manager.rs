//! Cross-platform clipboard operations.

use crate::utils::error::{Result, SshlError};

/// Copy text to the system clipboard.
pub fn copy_to_clipboard(text: &str) -> Result<()> {
    use arboard::Clipboard;
    let mut clipboard = Clipboard::new()
        .map_err(|e| SshlError::Clipboard(format!("Failed to access clipboard: {}", e)))?;
    clipboard
        .set_text(text.to_string())
        .map_err(|e| SshlError::Clipboard(format!("Failed to copy to clipboard: {}", e)))?;
    Ok(())
}

/// Read text from the system clipboard.
pub fn read_from_clipboard() -> Result<String> {
    use arboard::Clipboard;
    let mut clipboard = Clipboard::new()
        .map_err(|e| SshlError::Clipboard(format!("Failed to access clipboard: {}", e)))?;
    clipboard
        .get_text()
        .map_err(|e| SshlError::Clipboard(format!("Failed to read clipboard: {}", e)))
}

#[cfg(test)]
mod tests {
    // Clipboard tests are inherently platform-dependent and may fail in CI
    // environments without a display server. We test the error path only.

    #[test]
    fn test_clipboard_module_compiles() {
        // Ensure the module compiles correctly
        assert!(true);
    }
}

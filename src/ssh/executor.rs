//! Execute SSH commands by suspending/restoring TUI.

use std::process::Command;

use crate::ssh::command_builder::SshCommandBuilder;
use crate::utils::error::{Result, SshlError};

/// Execute an SSH connection by spawning a child process.
/// The TUI should be suspended before calling this and restored after.
pub fn execute_ssh(builder: &SshCommandBuilder) -> Result<i32> {
    let args = builder.build();
    if args.is_empty() {
        return Err(SshlError::SshExecution("Empty command".to_string()));
    }

    let program = &args[0];
    let cmd_args = &args[1..];

    let status = Command::new(program)
        .args(cmd_args)
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .status()
        .map_err(|e| SshlError::SshExecution(format!("Failed to execute SSH: {}", e)))?;

    Ok(status.code().unwrap_or(-1))
}

/// Execute a command to open the editor at a specific file and line.
pub fn open_editor(editor: &str, file: &str, line: usize) -> Result<i32> {
    let mut cmd = Command::new(editor);

    // Many editors support +line syntax
    if editor.contains("vim") || editor.contains("nvim") || editor.contains("vi") {
        cmd.arg(format!("+{}", line));
    }

    cmd.arg(file);

    let status = cmd
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .status()
        .map_err(|e| SshlError::SshExecution(format!("Failed to open editor: {}", e)))?;

    Ok(status.code().unwrap_or(-1))
}

/// Get the editor command from config or environment.
pub fn get_editor(config_editor: Option<&str>) -> String {
    if let Some(editor) = config_editor {
        if !editor.is_empty() {
            return editor.to_string();
        }
    }
    std::env::var("EDITOR").unwrap_or_else(|_| "vi".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_editor_from_config() {
        assert_eq!(get_editor(Some("nvim")), "nvim");
    }

    #[test]
    fn test_get_editor_empty_config() {
        let editor = get_editor(Some(""));
        // Should fallback to EDITOR env var or vi
        assert!(!editor.is_empty());
    }

    #[test]
    fn test_get_editor_none_config() {
        let editor = get_editor(None);
        assert!(!editor.is_empty());
    }

    #[test]
    fn test_command_building_for_execution() {
        let builder = SshCommandBuilder::new("test-host");
        let args = builder.build();
        assert_eq!(args[0], "ssh");
        assert_eq!(args[1], "test-host");
    }
}

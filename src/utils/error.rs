//! Custom error types for sshl application.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum SshlError {
    #[error("Failed to parse SSH config: {0}")]
    ConfigParse(String),

    #[error("Failed to read config file: {0}")]
    ConfigRead(#[from] std::io::Error),

    #[error("Invalid configuration: {0}")]
    ConfigInvalid(String),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Database migration failed: {0}")]
    Migration(String),

    #[error("Network timeout: {0}")]
    NetworkTimeout(String),

    #[error("Connection refused: {0}")]
    ConnectionRefused(String),

    #[error("GitHub API error: {0}")]
    GistApi(String),

    #[error("Authentication failed: {0}")]
    AuthFailed(String),

    #[error("Terminal error: {0}")]
    Terminal(String),

    #[error("Render error: {0}")]
    Render(String),

    #[error("SSH execution failed: {0}")]
    SshExecution(String),

    #[error("Clipboard error: {0}")]
    Clipboard(String),

    #[error("HTTP request error: {0}")]
    Http(String),
}

impl From<reqwest::Error> for SshlError {
    fn from(e: reqwest::Error) -> Self {
        SshlError::Http(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, SshlError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = SshlError::ConfigParse("invalid syntax".to_string());
        assert_eq!(
            err.to_string(),
            "Failed to parse SSH config: invalid syntax"
        );
    }

    #[test]
    fn test_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err: SshlError = io_err.into();
        assert!(matches!(err, SshlError::ConfigRead(_)));
    }

    #[test]
    fn test_result_type() {
        let ok: Result<i32> = Ok(42);
        assert_eq!(ok.unwrap(), 42);

        let err: Result<i32> = Err(SshlError::ConfigParse("test".to_string()));
        assert!(err.is_err());
    }
}

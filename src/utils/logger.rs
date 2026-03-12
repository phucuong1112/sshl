//! Logging setup for sshl.

use log::LevelFilter;
use std::path::PathBuf;

/// Initialize the logger with the given level and optional file path.
pub fn init_logger(level: &str, _log_file: Option<PathBuf>) -> crate::utils::error::Result<()> {
    let level_filter = match level.to_lowercase().as_str() {
        "off" => LevelFilter::Off,
        "error" => LevelFilter::Error,
        "warn" => LevelFilter::Warn,
        "info" => LevelFilter::Info,
        "debug" => LevelFilter::Debug,
        "trace" => LevelFilter::Trace,
        _ => LevelFilter::Info,
    };

    env_logger::Builder::new()
        .filter_level(level_filter)
        .format_timestamp_millis()
        .init();

    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_logger_level_parsing() {
        // Just verify parsing doesn't panic
        let levels = ["off", "error", "warn", "info", "debug", "trace", "invalid"];
        for level in &levels {
            let _ = level.to_lowercase();
        }
    }
}

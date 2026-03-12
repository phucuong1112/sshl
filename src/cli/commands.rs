//! CLI subcommand implementations.

use std::path::Path;

use crate::app::config::{self, AppConfig};
use crate::ssh::executor;
use crate::storage::{database, history};
use crate::utils::error::{Result, SshlError};

/// Handle the `config validate` command.
pub fn config_validate(config_path: &Path) -> Result<bool> {
    let cfg = config::load_config(config_path)?;
    let errors = config::validate_config(&cfg);

    if errors.is_empty() {
        println!("Configuration is valid.");
        Ok(true)
    } else {
        println!("Configuration errors:");
        for err in &errors {
            println!("  - {}", err);
        }
        Ok(false)
    }
}

/// Handle the `config show` command.
pub fn config_show(config_path: &Path) -> Result<()> {
    let cfg = config::load_config(config_path)?;
    let content =
        toml::to_string_pretty(&cfg).map_err(|e| SshlError::ConfigInvalid(e.to_string()))?;
    println!("{}", content);
    Ok(())
}

/// Handle the `config reset` command.
pub fn config_reset(config_path: &Path, backup: bool) -> Result<()> {
    if backup && config_path.exists() {
        let backup_path = config_path.with_extension("toml.bak");
        std::fs::copy(config_path, &backup_path)?;
        println!("Backup created at: {}", backup_path.display());
    }

    let default_config = AppConfig::default();
    config::save_config(&default_config, config_path)?;
    println!("Configuration reset to defaults.");
    Ok(())
}

/// Handle the `config edit` command.
pub fn config_edit(config_path: &Path, editor_config: Option<&str>) -> Result<()> {
    let editor = executor::get_editor(editor_config);

    // Create default config if it doesn't exist
    if !config_path.exists() {
        let default_config = AppConfig::default();
        config::save_config(&default_config, config_path)?;
    }

    executor::open_editor(&editor, &config_path.to_string_lossy(), 1)?;
    Ok(())
}

/// Handle the `db clear-history` command.
pub fn db_clear_history(db_path: &Path) -> Result<()> {
    let db = database::open_database(db_path)?;
    history::clear_history(&db)?;
    println!("Connection history cleared.");
    Ok(())
}

/// Handle the `db clear-cache` command.
pub fn db_clear_cache(db_path: &Path) -> Result<()> {
    let db = database::open_database(db_path)?;
    history::clear_cache(&db)?;
    println!("Latency cache cleared.");
    Ok(())
}

/// Handle the `db stats` command.
pub fn db_stats(db_path: &Path) -> Result<()> {
    let db = database::open_database(db_path)?;
    let stats = history::get_stats(&db)?;
    let size = database::database_size(db_path);

    println!("Database Statistics:");
    println!("  Total connections: {}", stats.total_connections);
    println!("  Unique hosts: {}", stats.unique_hosts);
    println!("  Cache entries: {}", stats.cache_entries);
    println!("  Database size: {} bytes", size);
    Ok(())
}

/// Handle the `db vacuum` command.
pub fn db_vacuum(db_path: &Path) -> Result<()> {
    let db = database::open_database(db_path)?;
    database::vacuum(&db)?;
    println!("Database vacuumed successfully.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_validate_default() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        // No file exists, should load defaults which are valid
        let result = config_validate(&path).unwrap();
        assert!(result);
    }

    #[test]
    fn test_config_reset() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        config_reset(&path, false).unwrap();
        assert!(path.exists());
    }

    #[test]
    fn test_db_stats_empty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        db_stats(&path).unwrap();
    }

    #[test]
    fn test_db_vacuum() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        let _db = database::open_database(&path).unwrap();
        db_vacuum(&path).unwrap();
    }
}

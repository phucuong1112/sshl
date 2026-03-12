//! SQLite connection pool and database initialization.

use rusqlite::Connection;
use std::path::Path;

use crate::storage::migrations;
use crate::utils::error::{Result, SshlError};

/// Open (or create) the SQLite database and run migrations.
pub fn open_database(path: &Path) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let db = Connection::open(path).map_err(SshlError::Database)?;

    // Enable WAL mode for better concurrency
    db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")
        .map_err(SshlError::Database)?;

    migrations::run_migrations(&db)?;

    Ok(db)
}

/// Open an in-memory database (for testing).
pub fn open_memory_database() -> Result<Connection> {
    let db = Connection::open_in_memory().map_err(SshlError::Database)?;
    migrations::run_migrations(&db)?;
    Ok(db)
}

/// Vacuum the database to reclaim space.
pub fn vacuum(db: &Connection) -> Result<()> {
    db.execute_batch("VACUUM;").map_err(SshlError::Database)?;
    Ok(())
}

/// Get the database file size in bytes.
pub fn database_size(path: &Path) -> u64 {
    std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_memory_database() {
        let db = open_memory_database().unwrap();
        // Verify tables exist
        let count: i64 = db
            .query_row("SELECT COUNT(*) FROM connections", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn test_open_file_database() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        let db = open_database(&path).unwrap();

        let count: i64 = db
            .query_row("SELECT COUNT(*) FROM connections", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);

        assert!(path.exists());
    }

    #[test]
    fn test_vacuum() {
        let db = open_memory_database().unwrap();
        vacuum(&db).unwrap();
    }

    #[test]
    fn test_database_size() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        let _db = open_database(&path).unwrap();

        let size = database_size(&path);
        assert!(size > 0);
    }
}

//! Schema migrations for the SQLite database.

use rusqlite::Connection;

use crate::utils::error::{Result, SshlError};

/// The current schema version.
pub const CURRENT_VERSION: i64 = 1;

/// Run all pending migrations.
pub fn run_migrations(db: &Connection) -> Result<()> {
    let current = get_schema_version(db)?;

    if current < 1 {
        migrate_v0_to_v1(db)?;
    }

    Ok(())
}

/// Get the current schema version.
fn get_schema_version(db: &Connection) -> Result<i64> {
    // Check if schema_version table exists
    let exists: bool = db
        .query_row(
            "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type='table' AND name='schema_version'",
            [],
            |row| row.get(0),
        )
        .map_err(SshlError::Database)?;

    if !exists {
        return Ok(0);
    }

    let version: i64 = db
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_version",
            [],
            |row| row.get(0),
        )
        .map_err(SshlError::Database)?;

    Ok(version)
}

/// Initial schema creation.
fn migrate_v0_to_v1(db: &Connection) -> Result<()> {
    db.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER PRIMARY KEY,
            applied_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS connections (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            host_name TEXT NOT NULL UNIQUE,
            last_connected_at INTEGER NOT NULL,
            connection_count INTEGER DEFAULT 1,
            created_at INTEGER NOT NULL,
            CONSTRAINT unique_host UNIQUE(host_name)
        );

        CREATE TABLE IF NOT EXISTS latency_cache (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            host_name TEXT NOT NULL UNIQUE,
            hostname_ip TEXT NOT NULL,
            port INTEGER NOT NULL DEFAULT 22,
            status TEXT NOT NULL,
            latency_ms INTEGER,
            checked_at INTEGER NOT NULL,
            error_message TEXT,
            CONSTRAINT unique_host_cache UNIQUE(host_name),
            CONSTRAINT valid_status CHECK(status IN ('online', 'offline', 'checking', 'unknown'))
        );

        CREATE INDEX IF NOT EXISTS idx_connections_last_used ON connections(last_connected_at DESC);
        CREATE INDEX IF NOT EXISTS idx_connections_count ON connections(connection_count DESC);
        CREATE INDEX IF NOT EXISTS idx_connections_host ON connections(host_name);
        CREATE INDEX IF NOT EXISTS idx_latency_checked ON latency_cache(checked_at);
        CREATE INDEX IF NOT EXISTS idx_latency_status ON latency_cache(status);

        INSERT OR REPLACE INTO schema_version (version, applied_at)
        VALUES (1, strftime('%s', 'now'));
        ",
    )
    .map_err(|e| SshlError::Migration(format!("v0->v1 migration failed: {}", e)))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_memory_db() -> Connection {
        Connection::open_in_memory().unwrap()
    }

    #[test]
    fn test_initial_migration() {
        let db = in_memory_db();
        run_migrations(&db).unwrap();

        let version = get_schema_version(&db).unwrap();
        assert_eq!(version, CURRENT_VERSION);
    }

    #[test]
    fn test_idempotent_migration() {
        let db = in_memory_db();
        run_migrations(&db).unwrap();
        run_migrations(&db).unwrap(); // Should not fail

        let version = get_schema_version(&db).unwrap();
        assert_eq!(version, CURRENT_VERSION);
    }

    #[test]
    fn test_tables_created() {
        let db = in_memory_db();
        run_migrations(&db).unwrap();

        // Verify connections table exists
        let count: i64 = db
            .query_row("SELECT COUNT(*) FROM connections", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);

        // Verify latency_cache table exists
        let count: i64 = db
            .query_row("SELECT COUNT(*) FROM latency_cache", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }
}

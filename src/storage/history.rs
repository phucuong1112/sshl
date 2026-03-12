//! History tracking: connection count and last used timestamps.

use rusqlite::Connection;

use crate::storage::models::{ConnectionRecord, DbStats};
use crate::utils::error::{Result, SshlError};

/// Get the current Unix timestamp.
fn current_timestamp() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Record a connection to a host.
pub fn record_connection(db: &Connection, host_name: &str) -> Result<()> {
    let now = current_timestamp();
    db.execute(
        "INSERT INTO connections (host_name, last_connected_at, connection_count, created_at)
         VALUES (?1, ?2, 1, ?2)
         ON CONFLICT(host_name) DO UPDATE SET
           last_connected_at = ?2,
           connection_count = connection_count + 1",
        rusqlite::params![host_name, now],
    )
    .map_err(SshlError::Database)?;
    Ok(())
}

/// Get hosts sorted by most recently used.
pub fn get_recent(db: &Connection, limit: usize) -> Result<Vec<ConnectionRecord>> {
    let mut stmt = db
        .prepare(
            "SELECT id, host_name, last_connected_at, connection_count, created_at
             FROM connections
             ORDER BY last_connected_at DESC
             LIMIT ?1",
        )
        .map_err(SshlError::Database)?;

    let rows = stmt
        .query_map(rusqlite::params![limit as i64], |row| {
            Ok(ConnectionRecord {
                id: row.get(0)?,
                host_name: row.get(1)?,
                last_connected_at: row.get(2)?,
                connection_count: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(SshlError::Database)?;

    let mut records = Vec::new();
    for row in rows {
        records.push(row.map_err(SshlError::Database)?);
    }
    Ok(records)
}

/// Get hosts sorted by most frequently used.
pub fn get_frequent(db: &Connection, limit: usize) -> Result<Vec<ConnectionRecord>> {
    let mut stmt = db
        .prepare(
            "SELECT id, host_name, last_connected_at, connection_count, created_at
             FROM connections
             ORDER BY connection_count DESC
             LIMIT ?1",
        )
        .map_err(SshlError::Database)?;

    let rows = stmt
        .query_map(rusqlite::params![limit as i64], |row| {
            Ok(ConnectionRecord {
                id: row.get(0)?,
                host_name: row.get(1)?,
                last_connected_at: row.get(2)?,
                connection_count: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(SshlError::Database)?;

    let mut records = Vec::new();
    for row in rows {
        records.push(row.map_err(SshlError::Database)?);
    }
    Ok(records)
}

/// Get a single connection record by host name.
pub fn get_connection(db: &Connection, host_name: &str) -> Result<Option<ConnectionRecord>> {
    let mut stmt = db
        .prepare(
            "SELECT id, host_name, last_connected_at, connection_count, created_at
             FROM connections WHERE host_name = ?1",
        )
        .map_err(SshlError::Database)?;

    let mut rows = stmt
        .query_map(rusqlite::params![host_name], |row| {
            Ok(ConnectionRecord {
                id: row.get(0)?,
                host_name: row.get(1)?,
                last_connected_at: row.get(2)?,
                connection_count: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(SshlError::Database)?;

    match rows.next() {
        Some(row) => Ok(Some(row.map_err(SshlError::Database)?)),
        None => Ok(None),
    }
}

/// Clear all connection history.
pub fn clear_history(db: &Connection) -> Result<()> {
    db.execute("DELETE FROM connections", [])
        .map_err(SshlError::Database)?;
    Ok(())
}

/// Clear latency cache.
pub fn clear_cache(db: &Connection) -> Result<()> {
    db.execute("DELETE FROM latency_cache", [])
        .map_err(SshlError::Database)?;
    Ok(())
}

/// Purge old latency cache entries (older than 30 days).
pub fn purge_old_cache(db: &Connection) -> Result<usize> {
    let threshold = current_timestamp() - 2_592_000; // 30 days
    let count = db
        .execute(
            "DELETE FROM latency_cache WHERE checked_at < ?1",
            rusqlite::params![threshold],
        )
        .map_err(SshlError::Database)?;
    Ok(count)
}

/// Get database statistics.
pub fn get_stats(db: &Connection) -> Result<DbStats> {
    let total_connections: i64 = db
        .query_row(
            "SELECT COALESCE(SUM(connection_count), 0) FROM connections",
            [],
            |row| row.get(0),
        )
        .map_err(SshlError::Database)?;

    let unique_hosts: i64 = db
        .query_row("SELECT COUNT(*) FROM connections", [], |row| row.get(0))
        .map_err(SshlError::Database)?;

    let cache_entries: i64 = db
        .query_row("SELECT COUNT(*) FROM latency_cache", [], |row| row.get(0))
        .map_err(SshlError::Database)?;

    Ok(DbStats {
        total_connections,
        unique_hosts,
        cache_entries,
        db_size_bytes: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::database::open_memory_database;

    fn setup_db() -> Connection {
        open_memory_database().unwrap()
    }

    #[test]
    fn test_record_connection() {
        let db = setup_db();
        record_connection(&db, "test-host").unwrap();

        let record = get_connection(&db, "test-host").unwrap().unwrap();
        assert_eq!(record.host_name, "test-host");
        assert_eq!(record.connection_count, 1);
    }

    #[test]
    fn test_record_connection_increments_count() {
        let db = setup_db();
        record_connection(&db, "test-host").unwrap();
        record_connection(&db, "test-host").unwrap();
        record_connection(&db, "test-host").unwrap();

        let record = get_connection(&db, "test-host").unwrap().unwrap();
        assert_eq!(record.connection_count, 3);
    }

    #[test]
    fn test_get_recent() {
        let db = setup_db();
        record_connection(&db, "host-a").unwrap();
        record_connection(&db, "host-b").unwrap();
        record_connection(&db, "host-c").unwrap();

        let recent = get_recent(&db, 10).unwrap();
        assert_eq!(recent.len(), 3);
    }

    #[test]
    fn test_get_frequent() {
        let db = setup_db();
        record_connection(&db, "host-a").unwrap();
        record_connection(&db, "host-b").unwrap();
        record_connection(&db, "host-b").unwrap();
        record_connection(&db, "host-b").unwrap();

        let frequent = get_frequent(&db, 10).unwrap();
        assert_eq!(frequent[0].host_name, "host-b");
        assert_eq!(frequent[0].connection_count, 3);
    }

    #[test]
    fn test_get_connection_not_found() {
        let db = setup_db();
        let record = get_connection(&db, "nonexistent").unwrap();
        assert!(record.is_none());
    }

    #[test]
    fn test_clear_history() {
        let db = setup_db();
        record_connection(&db, "host-a").unwrap();
        record_connection(&db, "host-b").unwrap();

        clear_history(&db).unwrap();

        let recent = get_recent(&db, 10).unwrap();
        assert!(recent.is_empty());
    }

    #[test]
    fn test_get_stats() {
        let db = setup_db();
        record_connection(&db, "host-a").unwrap();
        record_connection(&db, "host-a").unwrap();
        record_connection(&db, "host-b").unwrap();

        let stats = get_stats(&db).unwrap();
        assert_eq!(stats.total_connections, 3);
        assert_eq!(stats.unique_hosts, 2);
    }
}

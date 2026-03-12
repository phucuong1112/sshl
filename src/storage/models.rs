//! Database models for sshl.

use serde::{Deserialize, Serialize};

/// Represents a connection history record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionRecord {
    pub id: i64,
    pub host_name: String,
    pub last_connected_at: i64,
    pub connection_count: i64,
    pub created_at: i64,
}

/// Database statistics.
#[derive(Debug, Clone)]
pub struct DbStats {
    pub total_connections: i64,
    pub unique_hosts: i64,
    pub cache_entries: i64,
    pub db_size_bytes: u64,
}

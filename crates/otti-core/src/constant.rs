//! Constants of the crate.

/// The initial schema migration, embedded in the binary.
pub const MIGRATIONS_SQL: &str = include_str!("../migrations/0001_init.sql");

/// Schema version stored in SQLite's `user_version` after all migrations.
pub const SCHEMA_VERSION: i32 = 1;

/// Default heartbeat TTL in seconds. A superseded instance's heartbeat within
/// this window of its last seen time raises a conflict.
pub const DEFAULT_HEARTBEAT_TTL_S: u32 = 45;

/// Suffixes SQLite appends to a database file: the database itself (empty
/// suffix), the WAL journal and the shared-memory index. A backup must not
/// leave `-wal` or `-shm` sidecars next to its target.
pub const SQLITE_FILE_SUFFIXES: [&str; 3] = ["", "-wal", "-shm"];

/// Tables created by the schema migrations, in creation order.
pub const TABLES: [&str; 5] = ["reporters", "reports", "leases", "identity_links", "meta"];

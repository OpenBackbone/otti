//! Constants of the crate.

/// The initial schema migration, embedded in the binary.
pub(crate) const MIGRATIONS_SQL: &str = include_str!("../migrations/0001_init.sql");

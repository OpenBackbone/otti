//! Constants used only by the store integration tests.

use otti_api::REPORT_FORMAT;
use otti_core::constant::DEFAULT_HEARTBEAT_TTL_S;

/// File name of the SQLite database inside each test's temporary directory.
pub const DB_FILE_NAME: &str = "otti-store.sqlite";

/// Sample report fixture shared by the integration tests.
pub const REPORT_JSON: &str = include_str!("../data/report.json");

/// Top-level directory of the integration test data, relative to the crate root.
pub const TESTS_DIR: &str = "tests";
/// Directory holding test fixtures, relative to `TESTS_DIR`.
pub const FIXTURES_DIR: &str = "fixtures";
/// Subdirectory holding the graph fixtures.
pub const GRAPH_FIXTURES_SUBDIR: &str = "graph";
/// File extension of fixture files.
pub const FIXTURE_EXTENSION: &str = "yaml";
/// Path separator in fixture paths and globs.
pub const FIXTURE_PATH_SEPARATOR: &str = "/";
/// Glob prefix matching every fixture file before its extension.
pub const FIXTURE_GLOB_PREFIX: &str = "*.";
/// Literal value of `leases` in a fixture when the lease read failed.
pub const LEASES_FAILED_KEYWORD: &str = "failed";

/// Reporter name of the primary host fixture.
pub const HOST_A: &str = "host-a";
/// New name sent by the same reporter when its report is replaced.
pub const HOST_RENAMED: &str = "host-renamed";
/// VM reporter and local ID of the VM child fixture.
pub const VM_A1: &str = "vm-a1";
/// Replacement local ID of the VM child fixture.
pub const VM_A2: &str = "vm-a2";

/// Snapshot hash that does not match any stored report.
pub const HASH_A: &str = "hash-a";
/// Second snapshot hash that does not match any stored report.
pub const HASH_OTHER: &str = "other-hash";
/// Placeholder snapshot hash for tests that do not store a report.
pub const HASH_STORED: &str = "h";

/// Sequence number of every heartbeat sent by the tests.
pub const HEARTBEAT_SEQ: u64 = 1;

/// Report format the store must reject.
pub const UNSUPPORTED_FORMAT: u32 = REPORT_FORMAT + 1;

/// Base server time used across the tests (Unix seconds).
pub const T0_S: i64 = 1_000;
/// Server boot time used across the tests (Unix seconds).
pub const T_SERVER_BOOT_S: i64 = 900;
/// Reporter clock before `T0_S`, within the heartbeat TTL.
pub const T_SKEW_S: i64 = 990;
/// One second after `T0_S`.
pub const T_ONE_S_LATER_S: i64 = 1_001;
/// `leaving` from a stale instance.
pub const T_STALE_LEAVING_S: i64 = 1_005;
/// `leaving` from the current instance.
pub const T_CURRENT_LEAVING_S: i64 = 1_006;
/// A later heartbeat in the same test sequence.
pub const T_HEARTBEAT_LATER_S: i64 = 1_010;
/// Heartbeat that conflicts with the superseded instance's window.
pub const T_CONFLICT_S: i64 = 1_020;
/// Heartbeat with a hash that differs from the stored snapshot.
pub const T_HASH_OTHER_SENT_S: i64 = 1_030;
/// Server time of the heartbeat with a different hash.
pub const T_HASH_OTHER_NOW_S: i64 = 1_040;
/// Time of a replacement report or link.
pub const T_LATER_S: i64 = 1_100;
/// Heartbeat from a superseded instance just after the TTL expires.
pub const T_AFTER_TTL_S: i64 = T0_S + DEFAULT_HEARTBEAT_TTL_S as i64 + 1;

/// Number of lowercase hex characters in a SHA-256 revision hash.
pub const SHA256_HEX_LEN: usize = 64;

/// Key inserted into the `meta` table.
pub const META_KEY: &str = "schema";
/// Value inserted for `META_KEY`.
pub const META_VALUE: &str = "1";

/// Expected result of `PRAGMA integrity_check`.
pub const INTEGRITY_OK: &str = "ok";

/// Checks SQLite's schema version.
pub const PRAGMA_USER_VERSION_SQL: &str = include_str!("../sql/pragma_user_version.sql");
/// Counts tables matching a name in `sqlite_master`.
pub const TABLE_EXISTS_SQL: &str = include_str!("../sql/table_exists.sql");
/// Reads a reporter's identity hash and name.
pub const SELECT_REPORTER_SQL: &str = include_str!("../sql/select_reporter.sql");
/// Inserts a meta key/value pair.
pub const INSERT_META_SQL: &str = include_str!("../sql/insert_meta.sql");
/// Reads a meta value by key.
pub const SELECT_META_VALUE_SQL: &str = include_str!("../sql/select_meta_value.sql");
/// Inserts a lease row with unparseable UUID and timestamps.
pub const INSERT_UNREADABLE_LEASE_SQL: &str = include_str!("../sql/insert_unreadable_lease.sql");
/// Checks the database integrity.
pub const PRAGMA_INTEGRITY_CHECK_SQL: &str = include_str!("../sql/pragma_integrity_check.sql");
/// Counts stored reports.
pub const COUNT_REPORTS_SQL: &str = include_str!("../sql/count_reports.sql");

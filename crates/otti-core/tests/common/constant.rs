//! Constants used only by the integration tests.

use otti_api::REPORT_FORMAT;
use otti_core::constant::DEFAULT_HEARTBEAT_TTL_SECONDS;

/// File name of the SQLite database inside each test's temporary directory.
pub const DB_FILE_NAME: &str = "otti-store.sqlite";

/// Sample report fixture shared by the integration tests.
pub const REPORT_JSON: &str = include_str!("../data/report.json");
/// Report whose subject carries metadata above the default limit.
pub const OVERSIZED_METADATA_REPORT_JSON: &str =
    include_str!("../data/report_oversized_metadata.json");
/// Metadata limit below the size of the empty metadata JSON `{}` in bytes.
pub const TINY_METADATA_LIMIT_BYTES: u32 = 1;

/// Graph fixtures directory, relative to the crate root.
pub const GRAPH_FIXTURES_DIR: &str = "tests/fixtures/graph";
/// Graph fixtures glob, relative to the test file.
pub const GRAPH_FIXTURES_GLOB: &str = "fixtures/graph/*.yaml";
/// Impact fixtures, relative to the crate root (for reading the directory).
pub const IMPACT_FIXTURES_DIR: &str = "tests/fixtures/impact";
/// Impact fixtures, relative to the test file (for `insta::glob!`).
pub const IMPACT_FIXTURES_GLOB: &str = "fixtures/impact/*.yaml";
/// File extension of fixture files.
pub const FIXTURE_EXTENSION: &str = "yaml";
/// Literal value of `leases` in a fixture when the lease read failed.
pub const LEASES_FAILED_KEYWORD: &str = "failed";

/// Reporter name of the primary host fixture.
pub const HOST_A: &str = "host-a";
/// New name sent by the same reporter when its report is replaced.
pub const HOST_RENAMED: &str = "host-renamed";
/// Self-reporting subject reporter and child key of the VM child fixture.
pub const VM_A1: &str = "vm-a1";
/// Replacement child key of the VM child fixture.
pub const VM_A2: &str = "vm-a2";

/// Snapshot hash that does not match any stored report.
pub const HASH_A: &str = "hash-a";
/// Second snapshot hash that does not match any stored report.
pub const HASH_OTHER: &str = "other-hash";
/// Placeholder snapshot hash for tests that do not store a report.
pub const HASH_STORED: &str = "h";

/// Sequence number of every heartbeat sent by the tests.
pub const HEARTBEAT_SEQUENCE: u64 = 1;

/// Report format the store must reject.
pub const UNSUPPORTED_FORMAT: u32 = REPORT_FORMAT + 1;
/// Heartbeat TTL configured in the store TTL test, in seconds.
pub const CONFIGURED_HEARTBEAT_TTL_SECONDS: u32 = 120;

/// Base server time used across the tests (Unix seconds).
pub const T0_SECONDS: i64 = 1_000;
/// Server boot time used across the tests (Unix seconds).
pub const T_SERVER_BOOT_SECONDS: i64 = 900;
/// Reporter clock before `T0_SECONDS`, within the heartbeat TTL.
pub const T_SKEW_SECONDS: i64 = 990;
/// One second after `T0_SECONDS`.
pub const T_ONE_SECOND_LATER_SECONDS: i64 = 1_001;
/// `leaving` from a stale instance.
pub const T_STALE_LEAVING_SECONDS: i64 = 1_005;
/// `leaving` from the current instance.
pub const T_CURRENT_LEAVING_SECONDS: i64 = 1_006;
/// A later heartbeat in the same test sequence.
pub const T_HEARTBEAT_LATER_SECONDS: i64 = 1_010;
/// Heartbeat that conflicts with the superseded instance's window.
pub const T_CONFLICT_SECONDS: i64 = 1_020;
/// Heartbeat with a hash that differs from the stored snapshot.
pub const T_HASH_OTHER_SENT_SECONDS: i64 = 1_030;
/// Server time of the heartbeat with a different hash.
pub const T_HASH_OTHER_NOW_SECONDS: i64 = 1_040;
/// Time of a replacement report or link.
pub const T_LATER_SECONDS: i64 = 1_100;
/// Expiry time of join tokens in the token tests.
pub const T_JOIN_TOKEN_EXPIRY_SECONDS: i64 = 1_060;
/// Heartbeat from a superseded instance just after the TTL expires.
pub const T_AFTER_TTL_SECONDS: i64 = T0_SECONDS + DEFAULT_HEARTBEAT_TTL_SECONDS as i64 + 1;

/// Number of nodes in the synthetic benchmark input (#100 Acceptance).
pub const BENCHMARK_NODE_COUNT: usize = 1_000;
/// Number of timed benchmark runs; the fastest run is compared.
pub const BENCHMARK_RUNS: usize = 5;

/// Number of random cases the impact property test runs.
pub const PROPTEST_CASES: u32 = 64;
/// Per-case timeout in milliseconds for the impact property test.
pub const PROPTEST_TIMEOUT_MILLISECONDS: u32 = 5_000;
/// Maximum number of services in a random dependency graph.
pub const PROPTEST_MAX_NODES: usize = 8;
/// Maximum number of random `DependsOn` edges in a property-test graph.
pub const PROPTEST_MAX_EDGES: usize = 16;

/// Prefix of service names in generated synthetic inputs.
pub const SYNTHETIC_SERVICE_NAME_PREFIX: &str = "svc-";
/// Instance UUID of generated synthetic reports and their leases.
pub const SYNTHETIC_INSTANCE_ID: u128 = 1;
/// Sequence number of generated synthetic reports.
pub const REPORT_SEQUENCE: u64 = 1;
/// Replica count of nodes in generated synthetic inputs.
pub const SINGLE_REPLICA_COUNT: u32 = 1;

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
/// Inserts a lease row with unparseable UUID and timestamps.
pub const INSERT_UNREADABLE_LEASE_SQL: &str = include_str!("../sql/insert_unreadable_lease.sql");
/// Checks the database integrity.
pub const PRAGMA_INTEGRITY_CHECK_SQL: &str = include_str!("../sql/pragma_integrity_check.sql");
/// Counts stored reports.
pub const COUNT_REPORTS_SQL: &str = include_str!("../sql/count_reports.sql");
/// Reads the stored secret hash of one token.
pub const SELECT_TOKEN_SECRET_HASH_SQL: &str = include_str!("../sql/select_token_secret_hash.sql");
/// Inserts a row into the version-2 `identity_links` table by column position.
pub const INSERT_LEGACY_IDENTITY_LINK_SQL: &str =
    include_str!("../sql/insert_legacy_identity_link.sql");
/// Reads the migrated `identity_links` columns.
pub const SELECT_MIGRATED_IDENTITY_LINK_SQL: &str =
    include_str!("../sql/select_migrated_identity_link.sql");

/// Token text that does not match the `otti_<id>_<secret>` format.
pub const MALFORMED_TOKEN: &str = "not-an-otti-token";
/// Token secret that does not match a created token's secret.
pub const WRONG_TOKEN_SECRET: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";
/// Token ID that matches no stored token.
pub const UNKNOWN_TOKEN_ID: &str = "ffffffffffffffffffffffffffffffff";

/// Host name used in reference parsing tests.
pub const REFERENCE_HOST: &str = "host-b";
/// Group used in reference parsing tests.
pub const REFERENCE_GROUP: &str = "app";
/// Node name used in reference parsing tests.
pub const REFERENCE_NAME: &str = "web";
/// Bare node name used in reference parsing tests.
pub const REFERENCE_BARE_NODE_NAME: &str = "metrics";
/// Fully qualified service reference.
pub const REFERENCE_SERVICE: &str = "svc:host-b/app/web";
/// Fully qualified bare node reference.
pub const REFERENCE_BARE_NODE: &str = "ext:host-a/metrics";
/// Host node reference.
pub const REFERENCE_HOST_NODE: &str = "host:host-b";
/// Local reference without a group.
pub const REFERENCE_LOCAL_NAME: &str = "web";
/// Local reference with a group.
pub const REFERENCE_LOCAL_GROUP_NAME: &str = "app/web";
/// Three segments without a reference kind.
pub const REFERENCE_MALFORMED_THREE_SEGMENTS: &str = "a/b/c";
/// Container reference with a missing segment.
pub const REFERENCE_MALFORMED_SERVICE: &str = "svc:host-b/app";
/// Empty reference string.
pub const REFERENCE_MALFORMED_EMPTY: &str = "";
/// Reference with an unknown kind prefix.
pub const REFERENCE_UNKNOWN_KIND: &str = "url:host-a";

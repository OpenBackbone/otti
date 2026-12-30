//! Shared constants and helpers used only by the integration tests.

use otti_api::{Liveness, REPORT_FORMAT};
use otti_core::constant::{DEFAULT_HEARTBEAT_TTL_SECONDS, SCHEMA_VERSION};

/// Returns the running-single-instance liveness shared by generated nodes.
pub fn build_liveness() -> Liveness {
    Liveness {
        running: true,
        replicas: SINGLE_REPLICA_COUNT,
        running_replicas: SINGLE_REPLICA_COUNT,
    }
}

/// File name of the SQLite database inside each test's temporary directory.
pub const DB_FILE_NAME: &str = "otti-store.sqlite";
/// Empty string rejected where non-empty text is required.
pub const EMPTY_TEXT: &str = "";
/// Whitespace-only string rejected where non-blank text is required.
pub const BLANK_TEXT: &str = "   ";

/// Sample report fixture shared by the integration tests.
pub const REPORT_JSON: &str = include_str!("../data/report.json");
/// Report fixture of host-a with a database, a web service and a VM child.
pub const REPORT_HOST_JSON: &str = include_str!("../data/report_host.json");
/// Report whose subject carries metadata above the default limit.
pub const OVERSIZED_METADATA_REPORT_JSON: &str =
    include_str!("../data/report_oversized_metadata.json");
/// Report whose subject declares oversized metadata in a label.
pub const OVERSIZED_DECLARED_METADATA_REPORT_JSON: &str =
    include_str!("../data/report_oversized_declared_metadata.json");
/// Synthetic graph report with declared metadata, a reserved producer key and
/// a malformed metadata label.
pub const METADATA_GRAPH_REPORT_JSON: &str = include_str!("../data/report_metadata_graph.json");
/// Declared metadata key on the metadata graph fixture.
pub const METADATA_ROLE_KEY: &str = "role";
/// Declared metadata value on the metadata graph fixture.
pub const METADATA_ROLE_DECLARED_VALUE: &str = "synthetic-db";
/// Declared metadata value reported for the overridden key.
pub const METADATA_ROLE_REPORTED_VALUE: &str = "reported-loses";
/// Subject name and public ID of the metadata graph fixture host.
pub const METADATA_GRAPH_HOST_NAME: &str = "host-meta";
/// Producer metadata value on the metadata graph fixture.
pub const METADATA_GRAPH_PRODUCER_VALUE: &str = "linux";
/// Declared reserved-prefix metadata value on the metadata graph fixture.
pub const METADATA_GRAPH_RESERVED_DECLARED_VALUE: &str = "declared-loses";
/// Malformed metadata label key with a whitespace-only suffix.
pub const METADATA_WHITESPACE_LABEL_KEY: &str = "io.otti.metadata.   ";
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

/// Child key of the database container.
pub const HOST_A_DB_KEY: &str = "container:app/db";
/// Child key of the web container.
pub const HOST_A_WEB_KEY: &str = "container:app/web";
/// Public ID of the database container.
pub const HOST_A_DB_PUBLIC_ID: &str = "host-a/app/db";
/// Public ID of the web container.
pub const HOST_A_WEB_PUBLIC_ID: &str = "host-a/app/web";
/// Child key of the host's VM child.
pub const HOST_A_VM_KEY: &str = "vm:vm-a1";
/// Public ID of the host's VM child.
pub const HOST_A_VM_PUBLIC_ID: &str = "host-a/default/vm-a1";
/// Subject name shared by the duplicate-name change tests.
pub const DUPLICATE_NAME: &str = "host-dup";
/// Second reporter of the duplicate-name change tests.
pub const HOST_B: &str = "host-b";
/// Touch text that matches no node.
pub const MISSING_TOUCH: &str = "host-missing";
/// Internal node ID that matches no node in the model.
pub const MISSING_NODE_ID: &str = "missing-node";

/// Intent of the coordination change tests.
pub const CHANGE_INTENT: &str = "upgrade database";
/// Second intent of the coordination change tests.
pub const CHANGE_INTENT_OTHER: &str = "restart web";
/// Actor of the coordination change tests.
pub const CHANGE_ACTOR: &str = "test-operator";
/// Reason given when overriding an open change.
pub const CHANGE_OVERRIDE_REASON: &str = "planned maintenance";
/// Token ID that owns changes in store tests.
pub const CHANGE_OWNER_TOKEN_ID: &str = "owner-token";
/// Token ID of another owner in change tests.
pub const CHANGE_OTHER_TOKEN_ID: &str = "other-owner-token";
/// Custom lease length used by change tests, in seconds.
pub const CHANGE_CUSTOM_LEASE_SECONDS: u32 = 120;
/// Short lease length used by change expiry tests, in seconds.
pub const CHANGE_SHORT_LEASE_SECONDS: u32 = 60;
/// Renewed lease length used by change tests, in seconds.
pub const CHANGE_RENEWED_LEASE_SECONDS: u32 = 300;
/// Seconds after `T0_SECONDS` when the short change lease has expired.
pub const T_CHANGE_EXPIRED_SECONDS: i64 = T0_SECONDS + CHANGE_SHORT_LEASE_SECONDS as i64;
/// Offset before expiry at which a change is still open in boundary tests, in
/// microseconds.
pub const EXPIRY_BOUNDARY_BEFORE_MICROSECONDS: i64 = 1;
/// Offset after expiry at which a change is expired in boundary tests, in
/// microseconds.
pub const EXPIRY_BOUNDARY_AFTER_MICROSECONDS: i64 = 1;
/// ID of the version-4 change used by the expiry backfill test.
pub const MIGRATION_CHANGE_ID: &str = "change-migrated";
/// Opened-at timestamp of the version-4 change used by the expiry backfill
/// test.
pub const MIGRATION_CHANGE_OPENED_AT: &str = "1970-01-01T00:00:00Z";
/// Fractional expiry timestamp of the version-4 change used by the expiry
/// backfill test.
pub const CHANGE_FRACTIONAL_EXPIRES_AT: &str = "1970-01-01T00:16:42.5Z";
/// Unix nanoseconds expected for `CHANGE_FRACTIONAL_EXPIRES_AT`.
pub const CHANGE_FRACTIONAL_EXPIRES_AT_NANOSECONDS: i64 = 1_002_500_000_000;
/// Lease length of the version-4 change used by the expiry backfill test, in
/// seconds.
pub const CHANGE_FRACTIONAL_LEASE_SECONDS: u32 = 1_002;

/// Snapshot hash that does not match any stored report.
pub const HASH_A: &str = "hash-a";
/// Second snapshot hash that does not match any stored report.
pub const HASH_OTHER: &str = "other-hash";
/// Placeholder snapshot hash for tests that do not store a report.
pub const HASH_STORED: &str = "h";

/// Schema version newer than the migrations this build knows.
pub const FUTURE_SCHEMA_VERSION: i32 = SCHEMA_VERSION + 1;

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
/// Microseconds after `T0_SECONDS` at which a still-usable admin token expires
/// in sub-millisecond precision tests.
pub const ADMIN_TOKEN_EXPIRY_OFFSET_MICROSECONDS: i64 = 1;
/// Server time in year 2300, whose unix nanoseconds clamp to `i64::MAX`.
pub const T_CLAMPED_SECONDS: i64 = 10_413_792_000;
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
/// Inserts a version-4 change row before the expiry column exists.
pub const INSERT_VERSION_4_CHANGE_SQL: &str = include_str!("../sql/insert_version_4_change.sql");
/// Reads a change's unix nanosecond expiry.
pub const SELECT_CHANGE_EXPIRY_NANOSECONDS_SQL: &str =
    include_str!("../sql/select_change_expiry_nanoseconds.sql");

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
/// Reference with an unknown kind prefix.
pub const REFERENCE_UNKNOWN_KIND: &str = "url:host-a";

/// Alias used by route label tests.
pub const ROUTE_ALIAS: &str = "edge";
/// Route hostname used by route label tests.
pub const ROUTE_HOST: &str = "edge.example.test";
/// Local reference used as a route `.via` target in label tests.
pub const ROUTE_VIA_REFERENCE: &str = "db";
/// Longest valid label alias: one letter plus thirty valid characters.
pub const LABEL_ALIAS_MAXIMUM_LENGTH: &str = "abbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
/// Label alias one character longer than the maximum.
pub const LABEL_ALIAS_OVER_MAXIMUM_LENGTH: &str = "abbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
/// Valid label alias with a digit and a hyphen.
pub const LABEL_ALIAS_WITH_DIGIT_AND_HYPHEN: &str = "a1-b";
/// Invalid label alias containing an underscore.
pub const LABEL_ALIAS_WITH_UNDERSCORE: &str = "a_b";
/// Orphan `.note` label used in parse tests.
pub const ORPHAN_NOTE_LABEL_KEY: &str = "io.otti.depends_on.orphan.note";
/// Orphan `.via` label used in parse tests.
pub const ORPHAN_VIA_LABEL_KEY: &str = "io.otti.route.orphan.via";
/// Note value used in label tests.
pub const LABEL_NOTE_VALUE: &str = "via gateway";
/// Key of the cache sibling child added in label tests.
pub const HOST_A_CACHE_KEY: &str = "container:app/cache";
/// Name of the cache sibling child added in label tests.
pub const HOST_A_CACHE_NAME: &str = "cache";

/// Serial number shared by a merged host child and its subject.
pub const MERGED_VM_SERIAL: &str = "SN-MERGED-VM";
/// Child-reported metadata key preserved when a host child merges.
pub const MERGED_CHILD_METADATA_KEY: &str = "hardware";
/// Child-reported metadata value preserved when a host child merges.
pub const MERGED_CHILD_METADATA_VALUE: &str = "vmware";
/// Metadata key reported by both a subject and its merged host child.
pub const MERGED_SHARED_METADATA_KEY: &str = "shared";
/// Metadata value the host child reports for the shared key.
pub const MERGED_CHILD_SHARED_VALUE: &str = "child";
/// Metadata value the subject reports for the shared key.
pub const MERGED_SUBJECT_SHARED_VALUE: &str = "subject";
/// Metadata key reported only by the subject of a merge.
pub const MERGED_SUBJECT_METADATA_KEY: &str = "self";
/// Metadata value the subject reports for its own key.
pub const MERGED_SUBJECT_METADATA_VALUE: &str = "true";
/// Role declared by a metadata label on a merged host child.
pub const MERGED_CHILD_ROLE: &str = "host-child";
/// Alias of the dependency label on a merged host child.
pub const MERGED_DEPENDS_ON_ALIAS: &str = "database";
/// Route hostname declared by a merged host child.
pub const MERGED_ROUTE_HOST: &str = "vm-a1.example.test";
/// Unknown label key on a merged host child.
pub const MERGED_UNKNOWN_LABEL_KEY: &str = "io.otti.mystery";
/// Value of the unknown label on a merged host child.
pub const MERGED_UNKNOWN_LABEL_VALUE: &str = "value";

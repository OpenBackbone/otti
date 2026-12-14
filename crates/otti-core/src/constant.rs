//! Constants of the crate.

use crate::rules::RuleId;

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

/// Upserts the reporter row with its identity hash and display name.
pub const UPSERT_REPORTER_SQL: &str = include_str!("../sql/upsert_reporter.sql");
/// Upserts the latest report row for a reporter.
pub const UPSERT_REPORT_SQL: &str = include_str!("../sql/upsert_report.sql");
/// Reads the stored snapshot hash for one reporter.
pub const SELECT_REPORT_HASH_SQL: &str = include_str!("../sql/select_report_hash.sql");
/// Reads every stored report ordered by reporter.
pub const SELECT_REPORTS_SQL: &str = include_str!("../sql/select_reports.sql");
/// Reads the full lease row for one reporter.
pub const SELECT_LEASE_SQL: &str = include_str!("../sql/select_lease.sql");
/// Upserts the full lease row for a reporter.
pub const UPSERT_LEASE_SQL: &str = include_str!("../sql/upsert_lease.sql");
/// Reads every lease ordered by reporter.
pub const SELECT_LEASES_SQL: &str = include_str!("../sql/select_leases.sql");
/// Upserts one identity link.
pub const UPSERT_IDENTITY_LINK_SQL: &str = include_str!("../sql/upsert_identity_link.sql");
/// Reads every identity link ordered by VM reporter.
pub const SELECT_IDENTITY_LINKS_SQL: &str = include_str!("../sql/select_identity_links.sql");
/// Deletes the identity link of one VM reporter.
pub const DELETE_IDENTITY_LINK_SQL: &str = include_str!("../sql/delete_identity_link.sql");
/// Writes a consistent copy of the database to a path.
pub const VACUUM_INTO_SQL: &str = include_str!("../sql/vacuum_into.sql");

/// SQLite pragma selecting the journal mode.
pub const PRAGMA_JOURNAL_MODE: &str = "journal_mode";
/// Journal mode used by file-backed stores.
pub const JOURNAL_MODE_WAL: &str = "WAL";
/// SQLite pragma enforcing foreign key constraints.
pub const PRAGMA_FOREIGN_KEYS: &str = "foreign_keys";
/// Value enabling [`PRAGMA_FOREIGN_KEYS`].
pub const FOREIGN_KEYS_ENABLED: bool = true;
/// Value stored in `leases.server_epoch` while the field is reserved.
pub const DEFAULT_SERVER_EPOCH: i64 = 0;

/// Column index of `reports.reporter` in [`SELECT_REPORTS_SQL`].
pub const REPORT_COLUMN_REPORTER: usize = 0;
/// Column index of `reports.body` in [`SELECT_REPORTS_SQL`].
pub const REPORT_COLUMN_BODY: usize = 1;
/// Column index of `reports.hash` in [`SELECT_REPORTS_SQL`].
pub const REPORT_COLUMN_HASH: usize = 2;
/// Column index of `reports.received_at` in [`SELECT_REPORTS_SQL`].
pub const REPORT_COLUMN_RECEIVED_AT: usize = 3;

/// Column index of `hash` in [`SELECT_REPORT_HASH_SQL`].
pub const SELECT_REPORT_HASH_COLUMN: usize = 0;
/// Default boot grace period, in seconds.
pub const DEFAULT_BOOT_GRACE_S: u32 = 90;
/// Default TTL for a proxy report that does not set `ttl_s`, in seconds (24 h).
pub const DEFAULT_PROXY_TTL_S: u32 = 86_400;
/// Default maximum allowed `|sent_at - now|` of a heartbeat, in seconds.
pub const DEFAULT_CLOCK_SKEW_S: u32 = 30;

/// `com.docker.compose.project`: the Compose project name.
pub const PROJECT_LABEL: &str = "com.docker.compose.project";
/// `com.docker.compose.service`: the Compose service name.
pub const SERVICE_LABEL: &str = "com.docker.compose.service";
/// `com.docker.compose.config-hash`: present only for real service
/// containers, not one-off `compose run` containers.
pub const CONFIG_HASH_LABEL: &str = "com.docker.compose.config-hash";
/// `com.docker.compose.oneoff`: `"True"` for one-off `compose run`
/// containers.
pub const ONEOFF_LABEL: &str = "com.docker.compose.oneoff";
/// `com.docker.compose.depends_on`: comma-separated
/// `service:condition:restart` entries; empty for leaf services.
pub const DEPENDS_ON_LABEL: &str = "com.docker.compose.depends_on";
/// Separator between entries of `com.docker.compose.depends_on`.
pub const DEPENDS_ON_ENTRY_SEPARATOR: &str = ",";
/// Separator between the fields of one `com.docker.compose.depends_on` entry.
pub const DEPENDS_ON_FIELD_SEPARATOR: &str = ":";
/// `com.docker.compose.oneoff` value for one-off `compose run` containers.
pub const ONEOFF_TRUE: &str = "True";
/// Number of fields in one `com.docker.compose.depends_on` entry:
/// `service`, `condition` and `restart`.
pub const DEPENDS_ON_FIELD_COUNT: usize = 3;
/// `com.docker.compose.depends_on` restart field value that means `true`.
pub const DEPENDS_ON_RESTART_TRUE: &str = "true";

/// Separator between a reporter ID and its child key in internal node IDs.
pub const CHILD_KEY_SEPARATOR: &str = "#";
/// Prefix of a VM child key.
pub const VM_CHILD_PREFIX: &str = "vm:";
/// Prefix of a Compose container child key.
pub const CONTAINER_CHILD_PREFIX: &str = "ctr:";
/// Prefix of a native service child key.
pub const SERVICE_CHILD_PREFIX: &str = "svc:";
/// Separator between path segments in child keys and public IDs.
pub const ID_SEGMENT_SEPARATOR: &str = "/";

/// Wire ID of [`RuleId::NodeDuplicateName`].
pub const RULE_NODE_DUPLICATE_NAME: &str = "node.duplicate_name";
/// Wire ID of [`RuleId::ClockSkew`].
pub const RULE_CLOCK_SKEW: &str = "clock.skew";
/// Wire ID of [`RuleId::IdentityConflict`].
pub const RULE_IDENTITY_CONFLICT: &str = "identity.conflict";
/// Wire ID of [`RuleId::IdentityProposed`].
pub const RULE_IDENTITY_PROPOSED: &str = "identity.proposed";
/// Wire ID of [`RuleId::IdentityWeak`].
pub const RULE_IDENTITY_WEAK: &str = "identity.weak";
/// Wire ID of [`RuleId::LabelUnknownKey`].
pub const RULE_LABEL_UNKNOWN_KEY: &str = "label.unknown_key";
/// Wire ID of [`RuleId::LabelMalformed`].
pub const RULE_LABEL_MALFORMED: &str = "label.malformed";
/// Wire ID of [`RuleId::LabelNoteConflict`].
pub const RULE_LABEL_NOTE_CONFLICT: &str = "label.note_conflict";
/// Wire ID of [`RuleId::RefMalformed`].
pub const RULE_REF_MALFORMED: &str = "ref.malformed";
/// Wire ID of [`RuleId::RefDangling`].
pub const RULE_REF_DANGLING: &str = "ref.dangling";
/// Wire ID of [`RuleId::RefAmbiguous`].
pub const RULE_REF_AMBIGUOUS: &str = "ref.ambiguous";
/// Wire ID of [`RuleId::RefUnknownKind`].
pub const RULE_REF_UNKNOWN_KIND: &str = "ref.unknown_kind";
/// Wire ID of [`RuleId::RouteDuplicateHost`].
pub const RULE_ROUTE_DUPLICATE_HOST: &str = "route.duplicate_host";

/// Every rule, in stable declaration order.
pub const ALL_RULES: [RuleId; 13] = [
    RuleId::NodeDuplicateName,
    RuleId::ClockSkew,
    RuleId::IdentityConflict,
    RuleId::IdentityProposed,
    RuleId::IdentityWeak,
    RuleId::LabelUnknownKey,
    RuleId::LabelMalformed,
    RuleId::LabelNoteConflict,
    RuleId::RefMalformed,
    RuleId::RefDangling,
    RuleId::RefAmbiguous,
    RuleId::RefUnknownKind,
    RuleId::RouteDuplicateHost,
];

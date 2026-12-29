//! Constants of the crate.

use crate::rules::RuleId;

pub use otti_api::constant::LABEL_PREFIX;

/// The initial schema migration, embedded in the binary.
pub const MIGRATIONS_SQL: &str = include_str!("../migrations/0001_init.sql");
/// The tokens schema migration, embedded in the binary.
pub const TOKENS_MIGRATION_SQL: &str = include_str!("../migrations/0002_tokens.sql");
/// The identity link column rename migration, embedded in the binary.
pub const IDENTITY_LINK_NAMES_MIGRATION_SQL: &str =
    include_str!("../migrations/0003_identity_link_names.sql");
/// The coordination changes schema migration, embedded in the binary.
pub const CHANGES_MIGRATION_SQL: &str = include_str!("../migrations/0004_changes.sql");
/// The coordination change expiry column migration, embedded in the binary.
pub const CHANGE_EXPIRY_MIGRATION_SQL: &str = include_str!("../migrations/0005_change_expiry.sql");

/// Schema version stored in SQLite's `user_version` after the initial
/// migration.
pub const INITIAL_SCHEMA_VERSION: i32 = 1;
/// Schema version stored in SQLite's `user_version` after the tokens
/// migration.
pub const TOKENS_SCHEMA_VERSION: i32 = 2;
/// Schema version stored in SQLite's `user_version` after the identity link
/// column rename.
pub const IDENTITY_LINK_NAMES_SCHEMA_VERSION: i32 = 3;
/// Schema version stored in SQLite's `user_version` after the coordination
/// changes migration.
pub const CHANGES_SCHEMA_VERSION: i32 = 4;
/// Schema version stored in SQLite's `user_version` after all migrations.
pub const SCHEMA_VERSION: i32 = 5;

/// Default heartbeat TTL; a superseded heartbeat within this window of its last
/// seen time raises a conflict.
pub const DEFAULT_HEARTBEAT_TTL_SECONDS: u32 = 45;
/// Default lease length of a coordination change, in seconds.
pub const DEFAULT_CHANGE_LEASE_SECONDS: u32 = 3_600;
/// Largest lease length a coordination change may request, in seconds.
pub const DEFAULT_MAX_CHANGE_LEASE_SECONDS: u32 = 86_400;

/// Suffixes SQLite appends to a database file: the database itself, the WAL
/// journal and the shared-memory index.
pub const SQLITE_FILE_SUFFIXES: [&str; 3] = ["", "-wal", "-shm"];

/// Tables created by the schema migrations, in creation order.
pub const TABLES: [&str; 9] = [
    "reporters",
    "reports",
    "leases",
    "identity_links",
    "meta",
    "tokens",
    "changes",
    "change_nodes",
    "change_overrides",
];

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
/// Reads every identity link ordered by subject reporter.
pub const SELECT_IDENTITY_LINKS_SQL: &str = include_str!("../sql/select_identity_links.sql");
/// Deletes the identity link of one subject reporter.
pub const DELETE_IDENTITY_LINK_SQL: &str = include_str!("../sql/delete_identity_link.sql");
/// Writes a consistent copy of the database to a path.
pub const VACUUM_INTO_SQL: &str = include_str!("../sql/vacuum_into.sql");
/// Inserts one token row.
pub const INSERT_TOKEN_SQL: &str = include_str!("../sql/insert_token.sql");
/// Reads one token row by ID, including its secret hash.
pub const SELECT_TOKEN_SQL: &str = include_str!("../sql/select_token.sql");
/// Lists every token's metadata without secret hashes.
pub const SELECT_TOKENS_SQL: &str = include_str!("../sql/select_tokens.sql");
/// Revokes one token, keeping its first revocation time.
pub const REVOKE_TOKEN_SQL: &str = include_str!("../sql/revoke_token.sql");
/// Marks an unrevoked join token consumed.
pub const MARK_JOIN_TOKEN_CONSUMED_SQL: &str = include_str!("../sql/mark_join_token_consumed.sql");
/// Revokes every unrevoked collect token bound to one reporter.
pub const REVOKE_COLLECT_TOKENS_FOR_REPORTER_SQL: &str =
    include_str!("../sql/revoke_collect_tokens_for_reporter.sql");
/// Selects expiry timestamps of unrevoked, unconsumed admin tokens.
pub const SELECT_UNREVOKED_ADMIN_TOKEN_EXPIRIES_SQL: &str =
    include_str!("../sql/select_unrevoked_admin_token_expiries.sql");
/// Reads one meta value by key.
pub const SELECT_META_VALUE_SQL: &str = include_str!("../sql/select_meta_value.sql");
/// Inserts one meta key/value pair.
pub const INSERT_META_VALUE_SQL: &str = include_str!("../sql/insert_meta_value.sql");
/// Inserts one coordination change row.
pub const INSERT_CHANGE_SQL: &str = include_str!("../sql/insert_change.sql");
/// Inserts one node a change touches.
pub const INSERT_CHANGE_NODE_SQL: &str = include_str!("../sql/insert_change_node.sql");
/// Inserts one open change a change overrode.
pub const INSERT_CHANGE_OVERRIDE_SQL: &str = include_str!("../sql/insert_change_override.sql");
/// Reads one change row by ID, whatever its state.
pub const SELECT_CHANGE_SQL: &str = include_str!("../sql/select_change.sql");
/// Reads every stored open change ordered by ID.
pub const SELECT_OPEN_CHANGES_SQL: &str = include_str!("../sql/select_open_changes.sql");
/// Reads the stored touches of one change ordered by touch text.
pub const SELECT_CHANGE_NODES_SQL: &str = include_str!("../sql/select_change_nodes.sql");
/// Reads the stored overrides of one change ordered by overridden change.
pub const SELECT_CHANGE_OVERRIDES_SQL: &str = include_str!("../sql/select_change_overrides.sql");
/// Reads the stored touches of every stored open change ordered by change and
/// touch text.
pub const SELECT_OPEN_CHANGE_NODES_SQL: &str = include_str!("../sql/select_open_change_nodes.sql");
/// Reads the stored overrides of every stored open change ordered by change
/// and overridden change.
pub const SELECT_OPEN_CHANGE_OVERRIDES_SQL: &str =
    include_str!("../sql/select_open_change_overrides.sql");
/// Reads the ID and text expiry of changes whose unix nanosecond expiry is
/// still missing.
pub const SELECT_UNMIGRATED_CHANGE_EXPIRIES_SQL: &str =
    include_str!("../sql/select_unmigrated_change_expiries.sql");
/// Writes a change's expiry as unix nanoseconds.
pub const UPDATE_CHANGE_EXPIRY_NANOSECONDS_SQL: &str =
    include_str!("../sql/update_change_expiry_nanoseconds.sql");
/// Updates a change's lease length and expiry time.
pub const UPDATE_CHANGE_LEASE_SQL: &str = include_str!("../sql/update_change_lease.sql");
/// Marks a change closed at a server time.
pub const UPDATE_CHANGE_CLOSED_SQL: &str = include_str!("../sql/update_change_closed.sql");
/// Marks a change abandoned at a server time.
pub const UPDATE_CHANGE_ABANDONED_SQL: &str = include_str!("../sql/update_change_abandoned.sql");

/// Meta key recording the ID of the bootstrap admin token.
pub const META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID: &str = "bootstrap_admin_token_id";

/// SQLite pragma holding the schema version.
pub const PRAGMA_USER_VERSION: &str = "user_version";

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
pub const DEFAULT_BOOT_GRACE_SECONDS: u32 = 90;
/// Default maximum allowed `|sent_at - now|` of a heartbeat, in seconds.
pub const DEFAULT_CLOCK_SKEW_SECONDS: u32 = 30;
/// Default maximum size of one node's metadata JSON, in bytes.
pub const DEFAULT_MAX_METADATA_BYTES: u32 = 8_192;

/// Acceptance bound for `build_graph` on a synthetic 1,000-node input in
/// release builds (#100 Acceptance), in milliseconds.
pub const BUILD_GRAPH_BUDGET_MILLISECONDS: u64 = 50;

/// Separator between a reporter ID and its child key in internal node IDs.
pub const CHILD_KEY_SEPARATOR: &str = "#";
/// Separator between path segments in public IDs.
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

/// Separator between references in a label list.
pub const LABEL_LIST_SEPARATOR: &str = ",";
/// Suffix after [`LABEL_PREFIX`] of the shorthand `depends_on` label.
pub const DEPENDS_ON_SHORTHAND_LABEL_SUFFIX: &str = "depends_on";
/// Prefix after [`LABEL_PREFIX`] of long-form `depends_on` labels.
pub const DEPENDS_ON_LONG_LABEL_PREFIX: &str = "depends_on.";
/// Prefix after [`LABEL_PREFIX`] of route labels.
pub const ROUTE_LABEL_PREFIX: &str = "route.";
/// Suffix of a `depends_on.<alias>.target` key.
pub const TARGET_KEY_SUFFIX: &str = ".target";
/// Suffix of a `route.<alias>.host` key.
pub const HOST_KEY_SUFFIX: &str = ".host";
/// Suffix of a `route.<alias>.via` key.
pub const VIA_KEY_SUFFIX: &str = ".via";
/// Suffix of a `.note` key on `depends_on` and route declarations.
pub const NOTE_KEY_SUFFIX: &str = ".note";
/// Maximum alias length; an alias is `[a-z][a-z0-9-]{0,30}`.
pub const ALIAS_MAXIMUM_LENGTH: usize = 31;
/// Hyphen allowed after the first alias character.
pub const ALIAS_HYPHEN: char = '-';
/// A trailing root dot accepted once on a route hostname before validation.
pub const HOSTNAME_TRAILING_DOT: &str = ".";
/// Separator between a reference kind prefix and its body.
pub const REFERENCE_KIND_SEPARATOR: &str = ":";
/// Reference kind prefix for a `svc:` container reference.
pub const REFERENCE_KIND_SERVICE_PREFIX: &str = "svc:";
/// Reference kind prefix for an `ext:` bare node reference.
pub const REFERENCE_KIND_EXTERNAL_PREFIX: &str = "ext:";
/// Reference kind prefix for a `host:` host reference.
pub const REFERENCE_KIND_HOST_PREFIX: &str = "host:";
/// Prefix of the internal ID of a route node (`route:<hostname>`).
pub const ROUTE_NODE_ID_PREFIX: &str = "route:";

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

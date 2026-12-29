//! SQLite storage of the latest reports, leases and identity decisions.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use otti_api::constant::{TOKEN_FIELD_SEPARATOR, TOKEN_PREFIX};
use otti_api::{
    Change, ChangeOpenRequest, ChangeOpenResponse, ChangeState, ChangeTouch, Heartbeat,
    HeartbeatReply, NodeId, REPORT_FORMAT, Report, ReportedNode, ReporterId, Timestamp, TokenScope,
    TokenSummary, compute_snapshot_hash,
};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use rusqlite_migration::{HookError, HookResult, M, Migrations};
use serde::{Deserialize, Serialize};
use serde_rusqlite::{from_row, from_rows, to_params_named};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use crate::change::{ChangeError, derive_change_state, resolve_touch_node};
use crate::config::Config;
use crate::constant::{
    CHANGE_EXPIRY_MIGRATION_SQL, CHANGES_MIGRATION_SQL, DEFAULT_SERVER_EPOCH,
    DELETE_IDENTITY_LINK_SQL, FOREIGN_KEYS_ENABLED, IDENTITY_LINK_NAMES_MIGRATION_SQL,
    INSERT_CHANGE_NODE_SQL, INSERT_CHANGE_OVERRIDE_SQL, INSERT_CHANGE_SQL, INSERT_META_VALUE_SQL,
    INSERT_TOKEN_SQL, JOURNAL_MODE_WAL, MARK_JOIN_TOKEN_CONSUMED_SQL,
    META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID, MIGRATIONS_SQL, PRAGMA_FOREIGN_KEYS, PRAGMA_JOURNAL_MODE,
    REPORT_COLUMN_BODY, REPORT_COLUMN_HASH, REPORT_COLUMN_RECEIVED_AT, REPORT_COLUMN_REPORTER,
    REVOKE_COLLECT_TOKENS_FOR_REPORTER_SQL, REVOKE_TOKEN_SQL, SELECT_CHANGE_NODES_SQL,
    SELECT_CHANGE_OVERRIDES_SQL, SELECT_CHANGE_SQL, SELECT_IDENTITY_LINKS_SQL, SELECT_LEASE_SQL,
    SELECT_LEASES_SQL, SELECT_META_VALUE_SQL, SELECT_OPEN_CHANGE_NODES_SQL,
    SELECT_OPEN_CHANGE_OVERRIDES_SQL, SELECT_OPEN_CHANGES_SQL, SELECT_REPORT_HASH_COLUMN,
    SELECT_REPORT_HASH_SQL, SELECT_REPORTS_SQL, SELECT_TOKEN_SQL, SELECT_TOKENS_SQL,
    SELECT_UNMIGRATED_CHANGE_EXPIRIES_SQL, SELECT_UNREVOKED_ADMIN_TOKEN_EXPIRIES_SQL,
    TOKENS_MIGRATION_SQL, UPDATE_CHANGE_ABANDONED_SQL, UPDATE_CHANGE_CLOSED_SQL,
    UPDATE_CHANGE_EXPIRY_NANOSECONDS_SQL, UPDATE_CHANGE_LEASE_SQL, UPSERT_IDENTITY_LINK_SQL,
    UPSERT_LEASE_SQL, UPSERT_REPORT_SQL, UPSERT_REPORTER_SQL, VACUUM_INTO_SQL,
};
use crate::graph;
use crate::model::Model;
use crate::query;
use crate::token::{
    ParsedToken, compare_secret_hashes, generate_token_id, generate_token_secret,
    hash_token_secret, parse_presented_token,
};

/// The store's SQLite connection behind a mutex and its core configuration.
/// One server process owns a database; concurrent requests share this lock.
pub struct Store {
    connection: Mutex<rusqlite::Connection>,
    config: Config,
}

/// Everything `build_graph` needs, read atomically from the store.
#[derive(Debug, Clone, PartialEq)]
pub struct Inputs {
    /// Latest stored report per reporter.
    pub reports: Vec<StoredReport>,
    /// Stored leases, or `None` when reading leases failed.
    pub leases: Option<Vec<Lease>>,
    /// Confirmed subject ↔ host-child identity decisions.
    pub links: Vec<IdentityLink>,
}

/// A report as persisted in `reports`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoredReport {
    /// The reporter that sent the report.
    pub reporter: ReporterId,
    /// The full snapshot.
    pub report: Report,
    /// Snapshot hash of `report`.
    pub hash: String,
    /// Server time when the report was accepted.
    pub received_at: Timestamp,
}

/// A reporter's lease as consumed by `build_graph`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lease {
    /// The reporter that owns the lease.
    pub reporter: ReporterId,
    /// Agent process instance that currently owns the lease.
    pub instance_id: Uuid,
    /// Server time of the latest accepted heartbeat.
    pub last_seen_at: Timestamp,
    /// Reporter clock of the latest accepted heartbeat, for the `clock.skew`
    /// rule.
    pub last_sent_at: Timestamp,
    /// Lifecycle flag set by a goodbye or a superseded-instance conflict.
    #[serde(rename = "state_flag")]
    pub flag: LeaseFlag,
}

/// Persisted lifecycle flag of a lease (`leases.state_flag`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeaseFlag {
    /// Normal operation.
    None,
    /// The current instance sent a goodbye; the reporter is `stopped`.
    Leaving,
    /// A superseded instance heartbeated within the TTL.
    Conflict,
}

/// A confirmed self-reporting subject ↔ host child match stored in
/// `identity_links`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityLink {
    /// Reporter of the self-reporting subject.
    pub subject_reporter: ReporterId,
    /// Reporter whose report contains the host-side child.
    pub host_reporter: ReporterId,
    /// Key of the matched child in that host's report.
    pub child_key: String,
    /// Server time of the identity decision.
    pub decided_at: Timestamp,
}

/// Parameters for creating a token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewToken {
    /// Scope the token grants.
    pub scope: TokenScope,
    /// Reporter a `collect` token is bound to.
    pub reporter_id: Option<ReporterId>,
    /// Server time after which the token is rejected; `None` for no expiry.
    pub expires_at: Option<Timestamp>,
}

/// A newly created token whose secret is shown once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedToken {
    /// Full token in the `otti_<id>_<secret>` format.
    pub token: String,
    /// Secret-free metadata of the token.
    pub summary: TokenSummary,
}

/// Identity of an authenticated token, without its secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedToken {
    /// Token ID.
    pub id: String,
    /// Scope the token grants.
    pub scope: TokenScope,
    /// Reporter a `collect` token is bound to.
    pub reporter_id: Option<ReporterId>,
}

/// Why a presented token was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TokenRejection {
    /// The text does not match the `otti_<id>_<secret>` format.
    #[error("token is malformed")]
    Malformed,
    /// No token has the presented ID.
    #[error("token is unknown")]
    Unknown,
    /// The secret hash does not match the stored hash.
    #[error("token secret does not match")]
    InvalidSecret,
    /// The token has the wrong scope for the operation.
    #[error("token has the wrong scope")]
    WrongScope,
    /// The token was revoked.
    #[error("token is revoked")]
    Revoked,
    /// The token is past its expiry time.
    #[error("token is expired")]
    Expired,
    /// The token was already exchanged or otherwise consumed.
    #[error("token is consumed")]
    Consumed,
}

/// Why a token creation request is inconsistent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidTokenRequest {
    /// A `collect` token must be bound to a reporter.
    #[error("a collect token requires a reporter_id")]
    CollectRequiresReporter,
    /// Only a `collect` token may be bound to a reporter.
    #[error("only a collect token may set a reporter_id")]
    UnexpectedReporter,
}

/// A full `tokens` row including the secret hash.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct TokenRow {
    id: String,
    secret_hash: String,
    scope: TokenScope,
    reporter_id: Option<ReporterId>,
    created_at: Timestamp,
    expires_at: Option<Timestamp>,
    consumed_at: Option<Timestamp>,
    revoked_at: Option<Timestamp>,
}

/// Failure installing the bootstrap admin token; no metadata row is committed
/// on error.
#[derive(Debug)]
pub enum BootstrapAdminTokenError<PersistError> {
    /// A store operation failed.
    Store(StoreError),
    /// Persisting the created token failed; the transaction was rolled back.
    Persist(PersistError),
}

impl<PersistError> From<StoreError> for BootstrapAdminTokenError<PersistError> {
    fn from(error: StoreError) -> Self {
        BootstrapAdminTokenError::Store(error)
    }
}

impl<PersistError> From<rusqlite::Error> for BootstrapAdminTokenError<PersistError> {
    fn from(error: rusqlite::Error) -> Self {
        BootstrapAdminTokenError::Store(StoreError::from(error))
    }
}

/// Errors returned by [`Store`] operations.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// An SQLite operation failed.
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Applying schema migrations failed.
    #[error("migration error: {0}")]
    Migration(#[from] rusqlite_migration::Error),
    /// Encoding or decoding a report body failed.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    /// Formatting or parsing a stored timestamp failed.
    #[error("timestamp error: {0}")]
    Time(#[from] time::Error),
    /// `put_report` received an unsupported report format.
    #[error("unsupported report format {got} (expected {expected})")]
    UnsupportedFormat {
        /// The `format` value that was sent.
        got: u32,
        /// The only accepted format.
        expected: u32,
    },
    /// The store mutex was poisoned by a panicking thread.
    #[error("store lock poisoned")]
    Poisoned,
    /// `backup` refused to overwrite an existing file.
    #[error("backup target already exists: {0}")]
    BackupExists(PathBuf),
    /// `resolve_conflict` was given an instance that is not part of the lease.
    #[error("reporter {reporter:?} has no instance {instance_id}")]
    UnknownInstance {
        /// The reporter whose lease was inspected.
        reporter: ReporterId,
        /// The instance that did not match.
        instance_id: Uuid,
    },
    /// `put_report` received a node whose metadata is larger than the
    /// configured limit.
    #[error("metadata of node {key:?} exceeds {max_bytes} bytes")]
    MetadataTooLarge {
        /// Key of the node whose metadata is too large, as its reporter sent it.
        key: String,
        /// Largest metadata the config allows, in bytes.
        max_bytes: u32,
    },
    /// A created token request is inconsistent.
    #[error(transparent)]
    InvalidTokenRequest(#[from] InvalidTokenRequest),
    /// A presented or stored token was rejected.
    #[error(transparent)]
    TokenRejected(#[from] TokenRejection),
    /// A coordination change operation failed.
    #[error(transparent)]
    Change(#[from] ChangeError),
    /// Revoking the only usable admin token was refused.
    #[error("cannot revoke the last valid admin token")]
    LastAdminToken,
    /// No token has the requested ID.
    #[error("token {id} not found")]
    UnknownToken {
        /// The ID that matched no token.
        id: String,
    },
    /// The operating system random source failed.
    #[error("random source error: {0}")]
    Random(getrandom::Error),
}

/// A full `leases` row including the fields not exposed by [`Lease`].
#[derive(Debug, Clone, Serialize, Deserialize)]
struct LeaseRow {
    reporter: ReporterId,
    instance_id: Uuid,
    superseded_instance_id: Option<Uuid>,
    superseded_last_seen_at: Option<Timestamp>,
    last_seen_at: Timestamp,
    last_sent_at: Timestamp,
    state_flag: LeaseFlag,
    server_epoch: i64,
}

/// A full `changes` row including its stored lifecycle state.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ChangeRow {
    id: String,
    intent: String,
    actor: String,
    owner_token_id: String,
    state: ChangeState,
    opened_at: Timestamp,
    expires_at: Timestamp,
    lease_seconds: u32,
    closed_at: Option<Timestamp>,
    override_reason: Option<String>,
    expires_at_unix_nanoseconds: i64,
}

/// One stored `change_nodes` row.
#[derive(Debug, Clone, Deserialize)]
struct ChangeNodeRow {
    change_id: String,
    node_id: String,
    touch_text: String,
}

/// One stored `change_overrides` row.
#[derive(Debug, Clone, Deserialize)]
struct ChangeOverrideRow {
    change_id: String,
    overridden_change_id: String,
}

fn check_metadata_size(node: &ReportedNode, max_metadata_bytes: u32) -> Result<(), StoreError> {
    let metadata = otti_api::build_node_metadata(&node.metadata, &node.labels);
    let metadata_json = serde_json::to_string(&metadata)?;
    if metadata_json.len() <= max_metadata_bytes as usize {
        return Ok(());
    }
    Err(StoreError::MetadataTooLarge {
        key: node.key.clone(),
        max_bytes: max_metadata_bytes,
    })
}

fn encode_timestamp(timestamp: Timestamp) -> Result<String, StoreError> {
    timestamp
        .0
        .format(&Rfc3339)
        .map_err(time::Error::from)
        .map_err(StoreError::from)
}

fn decode_timestamp(text: &str) -> Result<Timestamp, StoreError> {
    OffsetDateTime::parse(text, &Rfc3339)
        .map(Timestamp)
        .map_err(time::Error::from)
        .map_err(StoreError::from)
}

fn serde_serialization_error(error: serde_rusqlite::Error) -> StoreError {
    StoreError::Json(<serde_json::Error as serde::ser::Error>::custom(error))
}

fn serde_deserialization_error(error: serde_rusqlite::Error) -> StoreError {
    StoreError::Json(<serde_json::Error as serde::de::Error>::custom(error))
}

fn lock_connection(
    connection: &Mutex<Connection>,
) -> Result<MutexGuard<'_, Connection>, StoreError> {
    let Ok(guard) = connection.lock() else {
        return Err(StoreError::Poisoned);
    };
    Ok(guard)
}

fn select_lease_row(
    connection: &Connection,
    reporter: &ReporterId,
) -> Result<Option<LeaseRow>, StoreError> {
    let mut statement = connection.prepare(SELECT_LEASE_SQL)?;
    let mut rows = statement.query(params![reporter.0.as_str()])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let lease = from_row::<LeaseRow>(row).map_err(serde_deserialization_error)?;
    Ok(Some(lease))
}

fn upsert_lease_row(connection: &Connection, row: &LeaseRow) -> Result<(), StoreError> {
    let named = to_params_named(row).map_err(serde_serialization_error)?;
    connection.execute(UPSERT_LEASE_SQL, named.to_slice().as_slice())?;
    Ok(())
}

fn build_token_summary(row: &TokenRow) -> TokenSummary {
    TokenSummary {
        id: row.id.clone(),
        scope: row.scope,
        reporter_id: row.reporter_id.clone(),
        created_at: row.created_at,
        expires_at: row.expires_at,
        consumed_at: row.consumed_at,
        revoked_at: row.revoked_at,
    }
}

fn create_token_row(
    scope: TokenScope,
    reporter_id: Option<ReporterId>,
    expires_at: Option<Timestamp>,
    now: Timestamp,
) -> Result<(TokenRow, String), StoreError> {
    let id = generate_token_id().map_err(StoreError::Random)?;
    let secret = generate_token_secret().map_err(StoreError::Random)?;
    let token = format!("{TOKEN_PREFIX}{id}{TOKEN_FIELD_SEPARATOR}{secret}");
    let row = TokenRow {
        id,
        secret_hash: hash_token_secret(&secret),
        scope,
        reporter_id,
        created_at: now,
        expires_at,
        consumed_at: None,
        revoked_at: None,
    };
    Ok((row, token))
}

fn insert_token_row(connection: &Connection, row: &TokenRow) -> Result<(), StoreError> {
    let named = to_params_named(row).map_err(serde_serialization_error)?;
    connection.execute(INSERT_TOKEN_SQL, named.to_slice().as_slice())?;
    Ok(())
}

fn select_token_row(connection: &Connection, id: &str) -> Result<Option<TokenRow>, StoreError> {
    let mut statement = connection.prepare(SELECT_TOKEN_SQL)?;
    let mut rows = statement.query(params![id])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let token = from_row::<TokenRow>(row).map_err(serde_deserialization_error)?;
    Ok(Some(token))
}

fn verify_presented_secret(row: &TokenRow, parsed: &ParsedToken) -> Result<(), StoreError> {
    let presented_hash = hash_token_secret(&parsed.secret);
    let matches: bool = compare_secret_hashes(&row.secret_hash, &presented_hash).into();
    if !matches {
        return Err(TokenRejection::InvalidSecret.into());
    }
    Ok(())
}

fn load_meta_value(connection: &Connection, key: &str) -> Result<Option<String>, StoreError> {
    let value = connection
        .query_row(SELECT_META_VALUE_SQL, params![key], |row| row.get(0))
        .optional()?;
    Ok(value)
}

fn count_valid_admin_tokens(connection: &Connection, now: Timestamp) -> Result<i64, StoreError> {
    let mut statement = connection.prepare(SELECT_UNREVOKED_ADMIN_TOKEN_EXPIRIES_SQL)?;
    let rows = statement.query_map([], |row| row.get::<_, Option<String>>(0))?;
    let mut count = 0;
    for row in rows {
        let expires_at = match row? {
            Some(text) => Some(decode_timestamp(&text)?),
            None => None,
        };
        if expires_at.is_none_or(|expires_at| now < expires_at) {
            count += 1;
        }
    }
    Ok(count)
}

fn validate_new_token(new_token: &NewToken) -> Result<(), StoreError> {
    match (new_token.scope, &new_token.reporter_id) {
        (TokenScope::Collect, None) => Err(InvalidTokenRequest::CollectRequiresReporter.into()),
        (TokenScope::Collect, Some(_)) => Ok(()),
        (_, Some(_)) => Err(InvalidTokenRequest::UnexpectedReporter.into()),
        (_, None) => Ok(()),
    }
}

/// Which instance a heartbeat or a conflict decision names, relative to a lease.
enum InstanceRole {
    /// The lease's current instance.
    Current,
    /// The instance the current one superseded.
    Superseded,
    /// Neither: a new instance.
    Other,
}

fn classify_instance_role(row: &LeaseRow, instance_id: Uuid) -> InstanceRole {
    match instance_id {
        id if id == row.instance_id => InstanceRole::Current,
        id if Some(id) == row.superseded_instance_id => InstanceRole::Superseded,
        _ => InstanceRole::Other,
    }
}

fn apply_heartbeat(
    row: LeaseRow,
    heartbeat: &Heartbeat,
    now: Timestamp,
    heartbeat_ttl: time::Duration,
) -> LeaseRow {
    match classify_instance_role(&row, heartbeat.instance_id) {
        InstanceRole::Current => renew_lease(row, heartbeat, now),
        InstanceRole::Superseded => flag_superseded_heartbeat(row, heartbeat, now, heartbeat_ttl),
        InstanceRole::Other => supersede_instance(row, heartbeat, now),
    }
}

/// The current instance heartbeats: renew, and resume after a goodbye.
fn renew_lease(mut row: LeaseRow, heartbeat: &Heartbeat, now: Timestamp) -> LeaseRow {
    row.last_seen_at = now;
    row.last_sent_at = heartbeat.sent_at;
    if row.state_flag == LeaseFlag::Leaving {
        row.state_flag = LeaseFlag::None;
    }
    row
}

/// A superseded instance heartbeats: a conflict if it was seen within the TTL.
fn flag_superseded_heartbeat(
    mut row: LeaseRow,
    heartbeat: &Heartbeat,
    now: Timestamp,
    heartbeat_ttl: time::Duration,
) -> LeaseRow {
    let within_ttl = row
        .superseded_last_seen_at
        .is_some_and(|last| now.0 - last.0 <= heartbeat_ttl);
    if !within_ttl {
        return row;
    }
    row.state_flag = LeaseFlag::Conflict;
    row.last_seen_at = now;
    row.last_sent_at = heartbeat.sent_at;
    row
}

/// A new instance heartbeats: it becomes current, the old one superseded.
fn supersede_instance(mut row: LeaseRow, heartbeat: &Heartbeat, now: Timestamp) -> LeaseRow {
    row.superseded_instance_id = Some(row.instance_id);
    row.superseded_last_seen_at = Some(row.last_seen_at);
    row.instance_id = heartbeat.instance_id;
    row.last_seen_at = now;
    row.last_sent_at = heartbeat.sent_at;
    row.state_flag = LeaseFlag::None;
    row
}

/// Clears the conflict and keeps the current instance.
fn keep_current(mut row: LeaseRow) -> LeaseRow {
    row.state_flag = LeaseFlag::None;
    row.superseded_instance_id = None;
    row.superseded_last_seen_at = None;
    row
}

/// Clears the conflict and makes the superseded instance current again.
fn keep_superseded(mut row: LeaseRow, keep: Uuid) -> LeaseRow {
    row.last_seen_at = row.superseded_last_seen_at.unwrap_or(row.last_seen_at);
    row.instance_id = keep;
    keep_current(row)
}

fn load_reports(connection: &Connection) -> Result<Vec<StoredReport>, StoreError> {
    let mut statement = connection.prepare(SELECT_REPORTS_SQL)?;
    let mut rows = statement.query([])?;
    let mut reports = Vec::new();
    while let Some(row) = rows.next()? {
        let reporter = ReporterId(row.get(REPORT_COLUMN_REPORTER)?);
        let body: String = row.get(REPORT_COLUMN_BODY)?;
        let hash: String = row.get(REPORT_COLUMN_HASH)?;
        let received_at: String = row.get(REPORT_COLUMN_RECEIVED_AT)?;
        let report = serde_json::from_str(&body)?;
        reports.push(StoredReport {
            reporter,
            report,
            hash,
            received_at: decode_timestamp(&received_at)?,
        });
    }
    Ok(reports)
}

fn load_leases(connection: &Connection) -> Option<Vec<Lease>> {
    let mut statement = connection.prepare(SELECT_LEASES_SQL).ok()?;
    let rows = statement.query([]).ok()?;
    let mut leases = Vec::new();
    for row in from_rows::<Lease>(rows) {
        leases.push(row.ok()?);
    }
    Some(leases)
}

fn load_links(connection: &Connection) -> Result<Vec<IdentityLink>, StoreError> {
    let mut statement = connection.prepare(SELECT_IDENTITY_LINKS_SQL)?;
    let rows = statement.query([])?;
    let mut links = Vec::new();
    for row in from_rows::<IdentityLink>(rows) {
        links.push(row.map_err(serde_deserialization_error)?);
    }
    Ok(links)
}

fn load_inputs(connection: &Connection) -> Result<Inputs, StoreError> {
    Ok(Inputs {
        reports: load_reports(connection)?,
        leases: load_leases(connection),
        links: load_links(connection)?,
    })
}

/// Converts a timestamp to unix nanoseconds, clamped to the 64-bit integer
/// range.
fn encode_timestamp_nanoseconds(timestamp: Timestamp) -> i64 {
    let nanoseconds = timestamp.0.unix_timestamp_nanos();
    let clamped = nanoseconds.clamp(i128::from(i64::MIN), i128::from(i64::MAX));
    clamped as i64
}

fn select_change_row(connection: &Connection, id: &str) -> Result<Option<ChangeRow>, StoreError> {
    let mut statement = connection.prepare(SELECT_CHANGE_SQL)?;
    let mut rows = statement.query(params![id])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let change = from_row::<ChangeRow>(row).map_err(serde_deserialization_error)?;
    Ok(Some(change))
}

fn select_existing_change(connection: &Connection, id: &str) -> Result<ChangeRow, StoreError> {
    select_change_row(connection, id)?
        .ok_or_else(|| ChangeError::NotFound { id: id.to_owned() }.into())
}

fn select_open_change_rows(
    connection: &Connection,
    now: Timestamp,
) -> Result<Vec<ChangeRow>, StoreError> {
    let mut statement = connection.prepare(SELECT_OPEN_CHANGES_SQL)?;
    let rows = statement.query(params![encode_timestamp_nanoseconds(now)])?;
    let mut changes = Vec::new();
    for row in from_rows::<ChangeRow>(rows) {
        changes.push(row.map_err(serde_deserialization_error)?);
    }
    Ok(changes)
}

fn load_change_nodes(
    connection: &Connection,
    change_id: &str,
) -> Result<Vec<ChangeNodeRow>, StoreError> {
    let mut statement = connection.prepare(SELECT_CHANGE_NODES_SQL)?;
    let rows = statement.query(params![change_id])?;
    let mut nodes = Vec::new();
    for row in from_rows::<ChangeNodeRow>(rows) {
        nodes.push(row.map_err(serde_deserialization_error)?);
    }
    Ok(nodes)
}

fn load_change_overrides(
    connection: &Connection,
    change_id: &str,
) -> Result<Vec<ChangeOverrideRow>, StoreError> {
    let mut statement = connection.prepare(SELECT_CHANGE_OVERRIDES_SQL)?;
    let rows = statement.query(params![change_id])?;
    let mut overrides = Vec::new();
    for row in from_rows::<ChangeOverrideRow>(rows) {
        overrides.push(row.map_err(serde_deserialization_error)?);
    }
    Ok(overrides)
}

fn load_open_change_nodes(
    connection: &Connection,
    now: Timestamp,
) -> Result<Vec<ChangeNodeRow>, StoreError> {
    let mut statement = connection.prepare(SELECT_OPEN_CHANGE_NODES_SQL)?;
    let rows = statement.query(params![encode_timestamp_nanoseconds(now)])?;
    let mut nodes = Vec::new();
    for row in from_rows::<ChangeNodeRow>(rows) {
        nodes.push(row.map_err(serde_deserialization_error)?);
    }
    Ok(nodes)
}

fn load_open_change_overrides(
    connection: &Connection,
    now: Timestamp,
) -> Result<Vec<ChangeOverrideRow>, StoreError> {
    let mut statement = connection.prepare(SELECT_OPEN_CHANGE_OVERRIDES_SQL)?;
    let rows = statement.query(params![encode_timestamp_nanoseconds(now)])?;
    let mut overrides = Vec::new();
    for row in from_rows::<ChangeOverrideRow>(rows) {
        overrides.push(row.map_err(serde_deserialization_error)?);
    }
    Ok(overrides)
}

fn collect_change_touches(nodes: &[ChangeNodeRow], change_id: &str) -> Vec<ChangeTouch> {
    nodes
        .iter()
        .filter(|row| row.change_id == change_id)
        .map(|row| ChangeTouch {
            text: row.touch_text.clone(),
            node: NodeId(row.node_id.clone()),
        })
        .collect()
}

fn collect_change_overrides(overrides: &[ChangeOverrideRow], change_id: &str) -> Vec<String> {
    overrides
        .iter()
        .filter(|row| row.change_id == change_id)
        .map(|row| row.overridden_change_id.clone())
        .collect()
}

fn build_change(
    row: ChangeRow,
    touches: Vec<ChangeTouch>,
    overrides: Vec<String>,
    now: Timestamp,
) -> Change {
    let state = derive_change_state(row.state, row.expires_at, now);
    Change {
        id: row.id,
        intent: row.intent,
        actor: row.actor,
        state,
        touches,
        owner_token_id: row.owner_token_id,
        opened_at: row.opened_at,
        expires_at: row.expires_at,
        lease_seconds: row.lease_seconds,
        closed_at: row.closed_at,
        override_reason: row.override_reason,
        overrides,
    }
}

fn assemble_change(
    connection: &Connection,
    row: ChangeRow,
    now: Timestamp,
) -> Result<Change, StoreError> {
    let nodes = load_change_nodes(connection, &row.id)?;
    let overrides = load_change_overrides(connection, &row.id)?;
    let touches = collect_change_touches(&nodes, &row.id);
    let change_overrides = collect_change_overrides(&overrides, &row.id);
    Ok(build_change(row, touches, change_overrides, now))
}

fn load_effective_open_changes(
    connection: &Connection,
    now: Timestamp,
) -> Result<Vec<Change>, StoreError> {
    let rows = select_open_change_rows(connection, now)?;
    let nodes = load_open_change_nodes(connection, now)?;
    let overrides = load_open_change_overrides(connection, now)?;
    let open_rows = rows
        .into_iter()
        .filter(|row| derive_change_state(row.state, row.expires_at, now) == ChangeState::Open);
    let mut changes = Vec::new();
    for row in open_rows {
        let touches = collect_change_touches(&nodes, &row.id);
        let change_overrides = collect_change_overrides(&overrides, &row.id);
        changes.push(build_change(row, touches, change_overrides, now));
    }
    Ok(changes)
}

fn resolve_change_touches(
    model: &Model,
    touch_texts: &[String],
) -> Result<Vec<ChangeTouch>, ChangeError> {
    let mut touches = Vec::with_capacity(touch_texts.len());
    for touch_text in touch_texts {
        let node = resolve_touch_node(model, touch_text)?;
        touches.push(ChangeTouch {
            text: touch_text.clone(),
            node,
        });
    }
    touches.sort_by(|left, right| left.text.cmp(&right.text));
    touches.dedup_by(|left, right| left.text == right.text);
    Ok(touches)
}

fn collect_touch_nodes(touches: &[ChangeTouch]) -> Vec<NodeId> {
    touches.iter().map(|touch| touch.node.clone()).collect()
}

fn find_conflicting_change_ids(
    model: &Model,
    new_touches: &[ChangeTouch],
    open_changes: &[Change],
) -> Vec<String> {
    let new_roots = collect_touch_nodes(new_touches);
    let new_blast_radius = query::compute_blast_radius(model, &new_roots);
    let mut conflicts = Vec::new();
    for change in open_changes {
        let roots = collect_touch_nodes(&change.touches);
        let blast_radius = query::compute_blast_radius(model, &roots);
        if !new_blast_radius.is_disjoint(&blast_radius) {
            conflicts.push(change.id.clone());
        }
    }
    conflicts.sort();
    conflicts
}

fn validate_change_request(request: &ChangeOpenRequest) -> Result<(), ChangeError> {
    if request.touches.is_empty() {
        return Err(ChangeError::EmptyTouches);
    }
    if request.intent.trim().is_empty() {
        return Err(ChangeError::EmptyIntent);
    }
    if request.actor.trim().is_empty() {
        return Err(ChangeError::EmptyActor);
    }
    validate_change_override_reason(request.override_reason.as_deref())
}

fn validate_change_override_reason(override_reason: Option<&str>) -> Result<(), ChangeError> {
    if override_reason.is_some_and(|reason| reason.trim().is_empty()) {
        return Err(ChangeError::EmptyOverrideReason);
    }
    Ok(())
}

fn validate_change_lease(lease_seconds: u32, max_lease_seconds: u32) -> Result<(), ChangeError> {
    if lease_seconds == 0 || lease_seconds > max_lease_seconds {
        return Err(ChangeError::InvalidLease { max_lease_seconds });
    }
    Ok(())
}

fn ensure_change_open_and_owned(
    row: &ChangeRow,
    caller_token_id: &str,
    is_admin: bool,
    now: Timestamp,
) -> Result<(), ChangeError> {
    if !is_admin && row.owner_token_id != caller_token_id {
        return Err(ChangeError::Forbidden { id: row.id.clone() });
    }
    let state = derive_change_state(row.state, row.expires_at, now);
    if state != ChangeState::Open {
        return Err(ChangeError::NotOpen { id: row.id.clone() });
    }
    Ok(())
}

fn insert_change_row(connection: &Connection, row: &ChangeRow) -> Result<(), StoreError> {
    let named = to_params_named(row).map_err(serde_serialization_error)?;
    connection.execute(INSERT_CHANGE_SQL, named.to_slice().as_slice())?;
    Ok(())
}

fn insert_change_touches(
    connection: &Connection,
    change_id: &str,
    touches: &[ChangeTouch],
) -> Result<(), StoreError> {
    for touch in touches {
        connection.execute(
            INSERT_CHANGE_NODE_SQL,
            params![change_id, touch.node.0.as_str(), touch.text.as_str()],
        )?;
    }
    Ok(())
}

fn insert_change_overrides(
    connection: &Connection,
    change_id: &str,
    overrides: &[String],
) -> Result<(), StoreError> {
    for override_id in overrides {
        connection.execute(
            INSERT_CHANGE_OVERRIDE_SQL,
            params![change_id, override_id.as_str()],
        )?;
    }
    Ok(())
}

impl Store {
    /// Opens or creates the database at `path` with the default core
    /// configuration, WAL, foreign keys and the latest schema.
    pub fn open(path: &Path) -> Result<Store, StoreError> {
        Store::open_with_config(path, Config::default())
    }

    /// Opens or creates the database at `path` with `config`, WAL, foreign
    /// keys and the latest schema.
    pub fn open_with_config(path: &Path, config: Config) -> Result<Store, StoreError> {
        let mut connection = Connection::open(path)?;
        connection.pragma_update(None, PRAGMA_JOURNAL_MODE, JOURNAL_MODE_WAL)?;
        connection.pragma_update(None, PRAGMA_FOREIGN_KEYS, FOREIGN_KEYS_ENABLED)?;
        migrations().to_latest(&mut connection)?;
        Ok(Store {
            connection: Mutex::new(connection),
            config,
        })
    }

    /// Opens a fresh in-memory database with the default core configuration
    /// and the latest schema, for tests.
    pub fn open_in_memory() -> Result<Store, StoreError> {
        Store::open_in_memory_with_config(Config::default())
    }

    /// Opens a fresh in-memory database with `config` and the latest schema,
    /// for tests.
    pub fn open_in_memory_with_config(config: Config) -> Result<Store, StoreError> {
        let mut connection = Connection::open_in_memory()?;
        connection.pragma_update(None, PRAGMA_FOREIGN_KEYS, FOREIGN_KEYS_ENABLED)?;
        migrations().to_latest(&mut connection)?;
        Ok(Store {
            connection: Mutex::new(connection),
            config,
        })
    }

    /// Stores a full snapshot for `reporter`, replacing its previous report;
    /// does not touch the lease. Rejects metadata above
    /// `Config::max_metadata_bytes` with [`StoreError::MetadataTooLarge`].
    pub fn put_report(
        &self,
        reporter: &ReporterId,
        report: &Report,
        now: Timestamp,
    ) -> Result<(), StoreError> {
        if report.format != REPORT_FORMAT {
            return Err(StoreError::UnsupportedFormat {
                got: report.format,
                expected: REPORT_FORMAT,
            });
        }
        let max_metadata_bytes = self.config.max_metadata_bytes;
        for node in std::iter::once(&report.subject).chain(&report.children) {
            check_metadata_size(node, max_metadata_bytes)?;
        }
        let hash = compute_snapshot_hash(report);
        let body = serde_json::to_string(report)?;
        let received_at = encode_timestamp(now)?;
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        transaction.execute(
            UPSERT_REPORTER_SQL,
            params![
                reporter.0.as_str(),
                reporter.0.as_str(),
                report.subject.name.as_str()
            ],
        )?;
        transaction.execute(
            UPSERT_REPORT_SQL,
            params![
                reporter.0.as_str(),
                body.as_str(),
                hash.as_str(),
                received_at.as_str()
            ],
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Renews or creates the lease for `reporter` and returns whether the agent
    /// must send a fresh snapshot.
    pub fn record_heartbeat(
        &self,
        reporter: &ReporterId,
        heartbeat: &Heartbeat,
        now: Timestamp,
    ) -> Result<HeartbeatReply, StoreError> {
        let heartbeat_ttl = time::Duration::seconds(i64::from(self.config.heartbeat_ttl_seconds));
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let stored_hash: Option<String> = transaction
            .query_row(
                SELECT_REPORT_HASH_SQL,
                params![reporter.0.as_str()],
                |row| row.get(SELECT_REPORT_HASH_COLUMN),
            )
            .optional()?;
        let want_snapshot = stored_hash.as_deref() != Some(heartbeat.snapshot_hash.as_str());
        let row = match select_lease_row(&transaction, reporter)? {
            Some(row) => apply_heartbeat(row, heartbeat, now, heartbeat_ttl),
            None => LeaseRow {
                reporter: reporter.clone(),
                instance_id: heartbeat.instance_id,
                superseded_instance_id: None,
                superseded_last_seen_at: None,
                last_seen_at: now,
                last_sent_at: heartbeat.sent_at,
                state_flag: LeaseFlag::None,
                server_epoch: DEFAULT_SERVER_EPOCH,
            },
        };
        upsert_lease_row(&transaction, &row)?;
        transaction.commit()?;
        Ok(HeartbeatReply { want_snapshot })
    }

    /// Marks the lease as leaving when `instance_id` is the current instance
    /// and no conflict is unresolved.
    pub fn record_leaving(
        &self,
        reporter: &ReporterId,
        instance_id: Uuid,
        now: Timestamp,
    ) -> Result<(), StoreError> {
        // `now` is reserved for recording when the goodbye was received.
        let _ = now;
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        if let Some(mut row) = select_lease_row(&transaction, reporter)?
            && row.instance_id == instance_id
            && row.state_flag != LeaseFlag::Conflict
        {
            row.state_flag = LeaseFlag::Leaving;
            upsert_lease_row(&transaction, &row)?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Resolves a conflicted lease by accepting `keep` as the current instance.
    pub fn resolve_conflict(&self, reporter: &ReporterId, keep: Uuid) -> Result<(), StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let Some(row) = select_lease_row(&transaction, reporter)? else {
            return Err(StoreError::UnknownInstance {
                reporter: reporter.clone(),
                instance_id: keep,
            });
        };
        let row = match classify_instance_role(&row, keep) {
            InstanceRole::Current => keep_current(row),
            InstanceRole::Superseded => keep_superseded(row, keep),
            InstanceRole::Other => {
                return Err(StoreError::UnknownInstance {
                    reporter: reporter.clone(),
                    instance_id: keep,
                });
            }
        };
        upsert_lease_row(&transaction, &row)?;
        transaction.commit()?;
        Ok(())
    }

    /// Stores a confirmed identity decision linking `subject_reporter` to
    /// `host_reporter`'s child `child_key`.
    pub fn link(
        &self,
        subject_reporter: &ReporterId,
        host_reporter: &ReporterId,
        child_key: &str,
        now: Timestamp,
    ) -> Result<(), StoreError> {
        let link = IdentityLink {
            subject_reporter: subject_reporter.clone(),
            host_reporter: host_reporter.clone(),
            child_key: child_key.to_owned(),
            decided_at: now,
        };
        let named = to_params_named(&link).map_err(serde_serialization_error)?;
        let connection = lock_connection(&self.connection)?;
        connection.execute(UPSERT_IDENTITY_LINK_SQL, named.to_slice().as_slice())?;
        Ok(())
    }

    /// Removes the identity decision for `subject_reporter`.
    pub fn unlink(&self, subject_reporter: &ReporterId) -> Result<(), StoreError> {
        let connection = lock_connection(&self.connection)?;
        connection.execute(
            DELETE_IDENTITY_LINK_SQL,
            params![subject_reporter.0.as_str()],
        )?;
        Ok(())
    }

    /// Reads every stored report, lease and identity link in one transaction.
    pub fn load(&self) -> Result<Inputs, StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let inputs = load_inputs(&transaction)?;
        transaction.commit()?;
        Ok(inputs)
    }

    /// Writes a consistent copy of the database to `path` without overwriting
    /// an existing file.
    pub fn backup(&self, path: &Path) -> Result<(), StoreError> {
        if path.exists() {
            return Err(StoreError::BackupExists(path.to_path_buf()));
        }
        let connection = lock_connection(&self.connection)?;
        let target = path.to_string_lossy();
        connection.execute(VACUUM_INTO_SQL, params![target.as_ref()])?;
        Ok(())
    }

    /// Creates a token with a random ID and secret, storing only the SHA-256
    /// hash of the secret.
    pub fn create_token(
        &self,
        new_token: &NewToken,
        now: Timestamp,
    ) -> Result<CreatedToken, StoreError> {
        validate_new_token(new_token)?;
        let (row, token) = create_token_row(
            new_token.scope,
            new_token.reporter_id.clone(),
            new_token.expires_at,
            now,
        )?;
        let connection = lock_connection(&self.connection)?;
        insert_token_row(&connection, &row)?;
        Ok(CreatedToken {
            token,
            summary: build_token_summary(&row),
        })
    }

    /// Lists every token's metadata without secrets, ordered by creation time
    /// and ID.
    pub fn list_tokens(&self) -> Result<Vec<TokenSummary>, StoreError> {
        let connection = lock_connection(&self.connection)?;
        let mut statement = connection.prepare(SELECT_TOKENS_SQL)?;
        let rows = statement.query([])?;
        let mut tokens = Vec::new();
        for row in from_rows::<TokenSummary>(rows) {
            tokens.push(row.map_err(serde_deserialization_error)?);
        }
        Ok(tokens)
    }

    /// Revokes the token with `id`, keeping its first revocation time; refuses
    /// to revoke the last usable admin token.
    pub fn revoke_token(&self, id: &str, now: Timestamp) -> Result<(), StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let Some(row) = select_token_row(&transaction, id)? else {
            return Err(StoreError::UnknownToken { id: id.to_owned() });
        };
        let target_is_usable_admin = row.scope == TokenScope::Admin
            && row.revoked_at.is_none()
            && row.consumed_at.is_none()
            && !row.expires_at.is_some_and(|expires_at| now >= expires_at);
        if target_is_usable_admin && count_valid_admin_tokens(&transaction, now)? <= 1 {
            return Err(StoreError::LastAdminToken);
        }
        let revoked_at = encode_timestamp(now)?;
        transaction.execute(REVOKE_TOKEN_SQL, params![id, revoked_at])?;
        transaction.commit()?;
        Ok(())
    }

    /// Authenticates a presented token, checking its secret hash and whether
    /// it is revoked, expired or consumed.
    pub fn authenticate_token(
        &self,
        presented_token: &str,
        now: Timestamp,
    ) -> Result<AuthenticatedToken, StoreError> {
        let parsed = parse_presented_token(presented_token)?;
        let connection = lock_connection(&self.connection)?;
        // Token IDs are not secret, so an unknown ID can return before hashing.
        let Some(row) = select_token_row(&connection, &parsed.id)? else {
            return Err(TokenRejection::Unknown.into());
        };
        verify_presented_secret(&row, &parsed)?;
        if row.revoked_at.is_some() {
            return Err(TokenRejection::Revoked.into());
        }
        if row.consumed_at.is_some() {
            return Err(TokenRejection::Consumed.into());
        }
        if row.expires_at.is_some_and(|expires_at| now >= expires_at) {
            return Err(TokenRejection::Expired.into());
        }
        Ok(AuthenticatedToken {
            id: row.id,
            scope: row.scope,
            reporter_id: row.reporter_id,
        })
    }

    /// Atomically consumes the join token `join_token_id` and creates a
    /// `collect` token bound to `reporter_id`, revoking any previous unrevoked
    /// `collect` token for that reporter.
    pub fn exchange_join_token(
        &self,
        join_token_id: &str,
        reporter_id: &ReporterId,
        now: Timestamp,
    ) -> Result<CreatedToken, StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let Some(row) = select_token_row(&transaction, join_token_id)? else {
            return Err(TokenRejection::Unknown.into());
        };
        if row.scope != TokenScope::Join {
            return Err(TokenRejection::WrongScope.into());
        }
        if row.revoked_at.is_some() {
            return Err(TokenRejection::Revoked.into());
        }
        if row.consumed_at.is_some() {
            return Err(TokenRejection::Consumed.into());
        }
        if row.expires_at.is_some_and(|expires_at| now >= expires_at) {
            return Err(TokenRejection::Expired.into());
        }
        let now_text = encode_timestamp(now)?;
        let consumed = transaction.execute(
            MARK_JOIN_TOKEN_CONSUMED_SQL,
            params![join_token_id, now_text],
        )?;
        if consumed == 0 {
            return Err(TokenRejection::Consumed.into());
        }
        transaction.execute(
            REVOKE_COLLECT_TOKENS_FOR_REPORTER_SQL,
            params![reporter_id.0.as_str(), now_text],
        )?;
        let (new_row, token) =
            create_token_row(TokenScope::Collect, Some(reporter_id.clone()), None, now)?;
        insert_token_row(&transaction, &new_row)?;
        transaction.commit()?;
        Ok(CreatedToken {
            token,
            summary: build_token_summary(&new_row),
        })
    }

    /// Creates the bootstrap admin token once and records its ID in `meta`;
    /// returns `None` when it was already created.
    pub fn ensure_bootstrap_admin_token(
        &self,
        now: Timestamp,
    ) -> Result<Option<CreatedToken>, StoreError> {
        let persisted =
            self.ensure_bootstrap_admin_token_with(now, |_| Ok::<(), std::convert::Infallible>(()));
        match persisted {
            Ok(created) => Ok(created),
            Err(BootstrapAdminTokenError::Store(error)) => Err(error),
            Err(BootstrapAdminTokenError::Persist(never)) => match never {},
        }
    }

    /// Creates the bootstrap admin token once and runs `persist` while the
    /// transaction is still open, committing the meta row only after `persist`
    /// succeeds.
    pub fn ensure_bootstrap_admin_token_with<PersistError>(
        &self,
        now: Timestamp,
        persist: impl FnOnce(&CreatedToken) -> Result<(), PersistError>,
    ) -> Result<Option<CreatedToken>, BootstrapAdminTokenError<PersistError>> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let existing = load_meta_value(&transaction, META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID)?;
        if existing.is_some() {
            return Ok(None);
        }
        let (row, token) = create_token_row(TokenScope::Admin, None, None, now)?;
        insert_token_row(&transaction, &row)?;
        let created = CreatedToken {
            token,
            summary: build_token_summary(&row),
        };
        persist(&created).map_err(BootstrapAdminTokenError::Persist)?;
        transaction.execute(
            INSERT_META_VALUE_SQL,
            params![META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID, row.id.as_str()],
        )?;
        transaction.commit()?;
        Ok(Some(created))
    }

    /// Reads the ID of the recorded bootstrap admin token, if any.
    pub fn get_bootstrap_admin_token_id(&self) -> Result<Option<String>, StoreError> {
        let connection = lock_connection(&self.connection)?;
        load_meta_value(&connection, META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID)
    }

    /// Opens a coordination change atomically with the store's core
    /// configuration, resolving its touches, refusing overlaps with
    /// effective-open changes, recording any overrides and returning the
    /// grouped blast radius computed from the same model.
    pub fn open_change(
        &self,
        request: &ChangeOpenRequest,
        owner_token_id: &str,
        now: Timestamp,
        server_boot: Timestamp,
    ) -> Result<ChangeOpenResponse, StoreError> {
        validate_change_request(request)?;
        let lease_seconds = request
            .lease_seconds
            .unwrap_or(self.config.change_lease_seconds);
        validate_change_lease(lease_seconds, self.config.max_change_lease_seconds)?;
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let inputs = load_inputs(&transaction)?;
        let model = graph::build_model(&inputs, now, server_boot, &self.config);
        let touches = resolve_change_touches(&model, &request.touches)?;
        let open_changes = load_effective_open_changes(&transaction, now)?;
        let conflicts = find_conflicting_change_ids(&model, &touches, &open_changes);
        if !conflicts.is_empty() && request.override_reason.is_none() {
            return Err(ChangeError::Conflict { conflicts }.into());
        }
        let expires_at = now.add_seconds(lease_seconds);
        let row = ChangeRow {
            id: Uuid::new_v4().to_string(),
            intent: request.intent.clone(),
            actor: request.actor.clone(),
            owner_token_id: owner_token_id.to_owned(),
            state: ChangeState::Open,
            opened_at: now,
            expires_at,
            lease_seconds,
            closed_at: None,
            override_reason: request.override_reason.clone(),
            expires_at_unix_nanoseconds: encode_timestamp_nanoseconds(expires_at),
        };
        insert_change_row(&transaction, &row)?;
        insert_change_touches(&transaction, &row.id, &touches)?;
        insert_change_overrides(&transaction, &row.id, &conflicts)?;
        let roots = collect_touch_nodes(&touches);
        let blast_radius = query::compute_blast_radius_sources(&model, &roots);
        let change = build_change(row, touches, conflicts, now);
        transaction.commit()?;
        Ok(ChangeOpenResponse {
            change,
            blast_radius,
        })
    }

    /// Lists the changes that are effectively open at `now`, ordered by ID.
    pub fn list_open_changes(&self, now: Timestamp) -> Result<Vec<Change>, StoreError> {
        let connection = lock_connection(&self.connection)?;
        load_effective_open_changes(&connection, now)
    }

    /// Reads one change by ID, deriving an expired open lease as abandoned.
    pub fn get_change(&self, id: &str, now: Timestamp) -> Result<Change, StoreError> {
        let connection = lock_connection(&self.connection)?;
        let row = select_existing_change(&connection, id)?;
        assemble_change(&connection, row, now)
    }

    /// Renews an open change's lease for its owner token or an admin.
    pub fn renew_change(
        &self,
        id: &str,
        caller_token_id: &str,
        is_admin: bool,
        lease_seconds: Option<u32>,
        now: Timestamp,
    ) -> Result<Change, StoreError> {
        let max_lease_seconds = self.config.max_change_lease_seconds;
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut row = select_existing_change(&transaction, id)?;
        ensure_change_open_and_owned(&row, caller_token_id, is_admin, now)?;
        let lease_seconds = lease_seconds.unwrap_or(row.lease_seconds);
        validate_change_lease(lease_seconds, max_lease_seconds)?;
        let expires_at = now.add_seconds(lease_seconds);
        let expires_at_text = encode_timestamp(expires_at)?;
        let expires_at_unix_nanoseconds = encode_timestamp_nanoseconds(expires_at);
        transaction.execute(
            UPDATE_CHANGE_LEASE_SQL,
            params![
                id,
                expires_at_text.as_str(),
                expires_at_unix_nanoseconds,
                lease_seconds
            ],
        )?;
        row.expires_at = expires_at;
        row.expires_at_unix_nanoseconds = expires_at_unix_nanoseconds;
        row.lease_seconds = lease_seconds;
        let change = assemble_change(&transaction, row, now)?;
        transaction.commit()?;
        Ok(change)
    }

    /// Closes an open change for its owner token or an admin.
    pub fn close_change(
        &self,
        id: &str,
        caller_token_id: &str,
        is_admin: bool,
        now: Timestamp,
    ) -> Result<Change, StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        finish_change(
            &mut connection,
            id,
            caller_token_id,
            is_admin,
            now,
            UPDATE_CHANGE_CLOSED_SQL,
            ChangeState::Closed,
        )
    }

    /// Abandons an open change for its owner token or an admin.
    pub fn abandon_change(
        &self,
        id: &str,
        caller_token_id: &str,
        is_admin: bool,
        now: Timestamp,
    ) -> Result<Change, StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        finish_change(
            &mut connection,
            id,
            caller_token_id,
            is_admin,
            now,
            UPDATE_CHANGE_ABANDONED_SQL,
            ChangeState::Abandoned,
        )
    }
}

/// Marks an open change closed or abandoned at `now` and returns it.
fn finish_change(
    connection: &mut Connection,
    id: &str,
    caller_token_id: &str,
    is_admin: bool,
    now: Timestamp,
    update_sql: &str,
    target_state: ChangeState,
) -> Result<Change, StoreError> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut row = select_existing_change(&transaction, id)?;
    ensure_change_open_and_owned(&row, caller_token_id, is_admin, now)?;
    let closed_at_text = encode_timestamp(now)?;
    transaction.execute(update_sql, params![id, closed_at_text.as_str()])?;
    row.state = target_state;
    row.closed_at = Some(now);
    let change = assemble_change(&transaction, row, now)?;
    transaction.commit()?;
    Ok(change)
}

/// Backfills unix nanosecond change expiry values inside the change expiry
/// migration.
fn backfill_change_expiry_hook(transaction: &Transaction) -> HookResult {
    for (id, expires_at) in select_unmigrated_change_expiries(transaction)? {
        backfill_change_expiry_row(transaction, &id, &expires_at)?;
    }
    Ok(())
}

/// Reads the ID and text expiry of changes that still need a nanosecond expiry.
fn select_unmigrated_change_expiries(
    connection: &Connection,
) -> Result<Vec<(String, String)>, HookError> {
    let mut statement = connection.prepare(SELECT_UNMIGRATED_CHANGE_EXPIRIES_SQL)?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut pending = Vec::new();
    for row in rows {
        pending.push(row?);
    }
    Ok(pending)
}

/// Backfills one change's unix nanosecond expiry from its stored text.
fn backfill_change_expiry_row(connection: &Connection, id: &str, expires_at: &str) -> HookResult {
    let expires_at = decode_timestamp(expires_at)
        .map_err(|error| HookError::Hook(format!("change {id}: {error}")))?;
    let nanoseconds = encode_timestamp_nanoseconds(expires_at);
    connection.execute(
        UPDATE_CHANGE_EXPIRY_NANOSECONDS_SQL,
        params![id, nanoseconds],
    )?;
    Ok(())
}

/// The ordered schema migrations embedded in the binary.
fn migrations() -> Migrations<'static> {
    Migrations::new(vec![
        M::up(MIGRATIONS_SQL),
        M::up(TOKENS_MIGRATION_SQL),
        M::up(IDENTITY_LINK_NAMES_MIGRATION_SQL),
        M::up(CHANGES_MIGRATION_SQL),
        M::up_with_hook(CHANGE_EXPIRY_MIGRATION_SQL, backfill_change_expiry_hook),
    ])
}

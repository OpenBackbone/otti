//! SQLite storage of the latest reports, leases and identity decisions.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use otti_api::{
    Heartbeat, HeartbeatReply, REPORT_FORMAT, Report, ReportedNode, ReporterId, Timestamp,
    compute_snapshot_hash,
};
use rusqlite::{Connection, OptionalExtension, params};
use rusqlite_migration::{M, Migrations};
use serde::{Deserialize, Serialize};
use serde_rusqlite::{from_row, from_rows, to_params_named};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use crate::config::Config;
use crate::constant::{
    DEFAULT_SERVER_EPOCH, DELETE_IDENTITY_LINK_SQL, FOREIGN_KEYS_ENABLED, JOURNAL_MODE_WAL,
    MIGRATIONS_SQL, PRAGMA_FOREIGN_KEYS, PRAGMA_JOURNAL_MODE, REPORT_COLUMN_BODY,
    REPORT_COLUMN_HASH, REPORT_COLUMN_RECEIVED_AT, REPORT_COLUMN_REPORTER,
    SELECT_IDENTITY_LINKS_SQL, SELECT_LEASE_SQL, SELECT_LEASES_SQL, SELECT_REPORT_HASH_COLUMN,
    SELECT_REPORT_HASH_SQL, SELECT_REPORTS_SQL, UPSERT_IDENTITY_LINK_SQL, UPSERT_LEASE_SQL,
    UPSERT_REPORT_SQL, UPSERT_REPORTER_SQL, VACUUM_INTO_SQL,
};

/// The store's SQLite connection behind a mutex.
pub struct Store {
    connection: Mutex<rusqlite::Connection>,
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

/// A confirmed reporter ↔ host child match stored in `identity_links`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityLink {
    /// The self-reporting subject's reporter.
    pub vm_reporter: ReporterId,
    /// The reporter that hosts the VM.
    pub host_reporter: ReporterId,
    /// Key of the matched child in that host's report.
    pub local_id: String,
    /// Server time of the identity decision.
    pub decided_at: Timestamp,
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

fn check_metadata_size(node: &ReportedNode, max_metadata_bytes: u32) -> Result<(), StoreError> {
    let metadata_json = serde_json::to_string(&node.metadata)?;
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
    connection.lock().map_err(|_| StoreError::Poisoned)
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
    ttl: time::Duration,
) -> LeaseRow {
    match classify_instance_role(&row, heartbeat.instance_id) {
        InstanceRole::Current => renew_lease(row, heartbeat, now),
        InstanceRole::Superseded => flag_superseded_heartbeat(row, heartbeat, now, ttl),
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
    ttl: time::Duration,
) -> LeaseRow {
    let within_ttl = row
        .superseded_last_seen_at
        .is_some_and(|last| now.0 - last.0 <= ttl);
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

impl Store {
    /// Opens or creates the database at `path` with WAL, foreign keys and the
    /// latest schema.
    pub fn open(path: &Path) -> Result<Store, StoreError> {
        let mut connection = Connection::open(path)?;
        connection.pragma_update(None, PRAGMA_JOURNAL_MODE, JOURNAL_MODE_WAL)?;
        connection.pragma_update(None, PRAGMA_FOREIGN_KEYS, FOREIGN_KEYS_ENABLED)?;
        migrations().to_latest(&mut connection)?;
        Ok(Store {
            connection: Mutex::new(connection),
        })
    }

    /// Opens a fresh in-memory database with the latest schema, for tests.
    pub fn open_in_memory() -> Result<Store, StoreError> {
        let mut connection = Connection::open_in_memory()?;
        connection.pragma_update(None, PRAGMA_FOREIGN_KEYS, FOREIGN_KEYS_ENABLED)?;
        migrations().to_latest(&mut connection)?;
        Ok(Store {
            connection: Mutex::new(connection),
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
        let max_metadata_bytes = Config::default().max_metadata_bytes;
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
        ttl: time::Duration,
    ) -> Result<HeartbeatReply, StoreError> {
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
            Some(row) => apply_heartbeat(row, heartbeat, now, ttl),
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

    /// Stores a confirmed identity decision linking `vm_reporter` to
    /// `host_reporter`'s VM child `local_id`.
    pub fn link(
        &self,
        vm_reporter: &ReporterId,
        host_reporter: &ReporterId,
        local_id: &str,
        now: Timestamp,
    ) -> Result<(), StoreError> {
        let link = IdentityLink {
            vm_reporter: vm_reporter.clone(),
            host_reporter: host_reporter.clone(),
            local_id: local_id.to_owned(),
            decided_at: now,
        };
        let named = to_params_named(&link).map_err(serde_serialization_error)?;
        let connection = lock_connection(&self.connection)?;
        connection.execute(UPSERT_IDENTITY_LINK_SQL, named.to_slice().as_slice())?;
        Ok(())
    }

    /// Removes the identity decision for `vm_reporter`.
    pub fn unlink(&self, vm_reporter: &ReporterId) -> Result<(), StoreError> {
        let connection = lock_connection(&self.connection)?;
        connection.execute(DELETE_IDENTITY_LINK_SQL, params![vm_reporter.0.as_str()])?;
        Ok(())
    }

    /// Reads every stored report, lease and identity link in one transaction.
    pub fn load(&self) -> Result<Inputs, StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let reports = load_reports(&transaction)?;
        let leases = load_leases(&transaction);
        let links = load_links(&transaction)?;
        transaction.commit()?;
        Ok(Inputs {
            reports,
            leases,
            links,
        })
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
}

/// The ordered schema migrations embedded in the binary.
fn migrations() -> Migrations<'static> {
    Migrations::new(vec![M::up(MIGRATIONS_SQL)])
}

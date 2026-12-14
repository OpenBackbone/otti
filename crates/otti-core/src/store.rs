//! SQLite storage of the latest reports, leases and identity decisions.
//!
//! One [`Store`] owns one writer connection behind a [`std::sync::Mutex`].
//! Every method takes the caller's `now`; the store never reads the clock.
//! The schema lives in `migrations/0001_init.sql` and is tracked with SQLite's
//! `user_version` by `rusqlite_migration`.
//!
//! Rows map to the structs below with `serde_rusqlite`; field names equal
//! column names. The `reports.body` JSON column is decoded with `serde_json`.
//! The serde derives also let test fixtures use these types directly.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use otti_api::{
    Heartbeat, HeartbeatReply, REPORT_FORMAT, Report, ReporterId, Timestamp, snapshot_hash,
};
use rusqlite::{Connection, OptionalExtension, params};
use rusqlite_migration::{M, Migrations};
use serde::{Deserialize, Serialize};
use serde_rusqlite::{from_row, from_rows, to_params_named};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use crate::constant::{
    DEFAULT_SERVER_EPOCH, DELETE_IDENTITY_LINK_SQL, FOREIGN_KEYS_ENABLED, JOURNAL_MODE_WAL,
    MIGRATIONS_SQL, PRAGMA_FOREIGN_KEYS, PRAGMA_JOURNAL_MODE, REPORT_COLUMN_BODY,
    REPORT_COLUMN_HASH, REPORT_COLUMN_RECEIVED_AT, REPORT_COLUMN_REPORTER,
    SELECT_IDENTITY_LINKS_SQL, SELECT_LEASE_SQL, SELECT_LEASES_SQL, SELECT_REPORT_HASH_COLUMN,
    SELECT_REPORT_HASH_SQL, SELECT_REPORTS_SQL, UPSERT_IDENTITY_LINK_SQL, UPSERT_LEASE_SQL,
    UPSERT_REPORT_SQL, UPSERT_REPORTER_SQL, VACUUM_INTO_SQL,
};

/// The store's connection and schema version wrapper.
pub struct Store {
    conn: Mutex<rusqlite::Connection>,
}

/// Everything `build_graph` needs, read atomically from the store.
///
/// All vectors are ordered by reporter for determinism.
#[derive(Debug, Clone, PartialEq)]
pub struct Inputs {
    /// Latest stored report per reporter.
    pub reports: Vec<StoredReport>,
    /// Stored leases, or `None` when reading leases failed. `None` makes
    /// `build_graph` treat every agent reporter as `unknown`, never `lost`;
    /// `Some(vec![])` means there are genuinely no leases.
    pub leases: Option<Vec<Lease>>,
    /// Confirmed VM ↔ host identity decisions.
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
    /// `snapshot_hash` of `report`.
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
    /// Reporter clock (`Heartbeat::sent_at`) of the latest accepted
    /// heartbeat; used only for the `clock.skew` rule.
    pub last_sent_at: Timestamp,
    /// Lifecycle flag set by `leaving` or by a superseded-instance conflict.
    #[serde(rename = "state_flag")]
    pub flag: LeaseFlag,
}

/// Persisted lifecycle flag of a lease (`leases.state_flag`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeaseFlag {
    /// Normal operation.
    None,
    /// The current instance sent `leaving`; the reporter is `stopped`.
    Leaving,
    /// A superseded instance heartbeated within the TTL; needs
    /// `resolve_conflict`.
    Conflict,
}

/// A confirmed VM reporter ↔ host child match stored in `identity_links`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityLink {
    /// The VM's reporter.
    pub vm_reporter: ReporterId,
    /// The host reporter whose `Child::Vm` is matched.
    pub host_reporter: ReporterId,
    /// `VmChild::local_id` on that host.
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
    /// `put_report` received a report whose `format` is not
    /// [`otti_api::REPORT_FORMAT`].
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
    /// `resolve_conflict` was given an instance that is neither the current
    /// nor the superseded one for that reporter.
    #[error("reporter {reporter:?} has no instance {instance_id}")]
    UnknownInstance {
        /// The reporter whose lease was inspected.
        reporter: ReporterId,
        /// The instance that did not match.
        instance_id: Uuid,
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

fn lock_connection(conn: &Mutex<Connection>) -> Result<MutexGuard<'_, Connection>, StoreError> {
    conn.lock().map_err(|_| StoreError::Poisoned)
}

fn select_lease_row(
    conn: &Connection,
    reporter: &ReporterId,
) -> Result<Option<LeaseRow>, StoreError> {
    let mut statement = conn.prepare(SELECT_LEASE_SQL)?;
    let mut rows = statement.query(params![reporter.0.as_str()])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let lease = from_row::<LeaseRow>(row).map_err(serde_deserialization_error)?;
    Ok(Some(lease))
}

fn upsert_lease_row(conn: &Connection, row: &LeaseRow) -> Result<(), StoreError> {
    let named = to_params_named(row).map_err(serde_serialization_error)?;
    conn.execute(UPSERT_LEASE_SQL, named.to_slice().as_slice())?;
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

fn instance_role(row: &LeaseRow, instance_id: Uuid) -> InstanceRole {
    match instance_id {
        id if id == row.instance_id => InstanceRole::Current,
        id if Some(id) == row.superseded_instance_id => InstanceRole::Superseded,
        _ => InstanceRole::Other,
    }
}

fn apply_heartbeat(row: LeaseRow, hb: &Heartbeat, now: Timestamp, ttl: time::Duration) -> LeaseRow {
    match instance_role(&row, hb.instance_id) {
        InstanceRole::Current => renew_lease(row, hb, now),
        InstanceRole::Superseded => flag_superseded_heartbeat(row, hb, now, ttl),
        InstanceRole::Other => supersede_instance(row, hb, now),
    }
}

/// The current instance heartbeats: renew, and resume after `leaving`.
fn renew_lease(mut row: LeaseRow, hb: &Heartbeat, now: Timestamp) -> LeaseRow {
    row.last_seen_at = now;
    row.last_sent_at = hb.sent_at;
    if row.state_flag == LeaseFlag::Leaving {
        row.state_flag = LeaseFlag::None;
    }
    row
}

/// A superseded instance heartbeats: a conflict if it was seen within the TTL.
fn flag_superseded_heartbeat(
    mut row: LeaseRow,
    hb: &Heartbeat,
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
    row.last_sent_at = hb.sent_at;
    row
}

/// A new instance heartbeats: it becomes current, the old one superseded.
fn supersede_instance(mut row: LeaseRow, hb: &Heartbeat, now: Timestamp) -> LeaseRow {
    row.superseded_instance_id = Some(row.instance_id);
    row.superseded_last_seen_at = Some(row.last_seen_at);
    row.instance_id = hb.instance_id;
    row.last_seen_at = now;
    row.last_sent_at = hb.sent_at;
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

fn load_reports(conn: &Connection) -> Result<Vec<StoredReport>, StoreError> {
    let mut statement = conn.prepare(SELECT_REPORTS_SQL)?;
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

fn load_leases(conn: &Connection) -> Option<Vec<Lease>> {
    let mut statement = conn.prepare(SELECT_LEASES_SQL).ok()?;
    let rows = statement.query([]).ok()?;
    let mut leases = Vec::new();
    for row in from_rows::<Lease>(rows) {
        leases.push(row.ok()?);
    }
    Some(leases)
}

fn load_links(conn: &Connection) -> Result<Vec<IdentityLink>, StoreError> {
    let mut statement = conn.prepare(SELECT_IDENTITY_LINKS_SQL)?;
    let rows = statement.query([])?;
    let mut links = Vec::new();
    for row in from_rows::<IdentityLink>(rows) {
        links.push(row.map_err(serde_deserialization_error)?);
    }
    Ok(links)
}

impl Store {
    /// Opens (or creates) the database at `path`, enables WAL and foreign
    /// keys, and migrates the schema to the latest version.
    pub fn open(path: &Path) -> Result<Store, StoreError> {
        let mut conn = Connection::open(path)?;
        conn.pragma_update(None, PRAGMA_JOURNAL_MODE, JOURNAL_MODE_WAL)?;
        conn.pragma_update(None, PRAGMA_FOREIGN_KEYS, FOREIGN_KEYS_ENABLED)?;
        migrations().to_latest(&mut conn)?;
        Ok(Store {
            conn: Mutex::new(conn),
        })
    }

    /// Opens a fresh in-memory database with the latest schema, for tests.
    ///
    /// SQLite ignores WAL for in-memory databases; everything else matches
    /// [`Store::open`].
    pub fn open_in_memory() -> Result<Store, StoreError> {
        let mut conn = Connection::open_in_memory()?;
        conn.pragma_update(None, PRAGMA_FOREIGN_KEYS, FOREIGN_KEYS_ENABLED)?;
        migrations().to_latest(&mut conn)?;
        Ok(Store {
            conn: Mutex::new(conn),
        })
    }

    /// Stores a full snapshot for `reporter`, replacing its previous report.
    ///
    /// Validates `report.format == otti_api::REPORT_FORMAT` (deeper than one
    /// level of children is already impossible by the `otti_api` types),
    /// computes `snapshot_hash` and records `now` as `received_at`. The
    /// reporter row is upserted with `name = report.subject.name` and
    /// `identity_hash = reporter.0` (M1 has no separate identity hash input).
    /// Does not touch the lease.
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
        let hash = snapshot_hash(report);
        let body = serde_json::to_string(report)?;
        let received_at = encode_timestamp(now)?;
        let mut conn = lock_connection(&self.conn)?;
        let transaction = conn.transaction()?;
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

    /// Renews or creates the lease for `reporter` and returns whether the
    /// agent must send a fresh snapshot.
    ///
    /// - `want_snapshot` is `true` when no report is stored for `reporter` or
    ///   the stored `hash` differs from `hb.snapshot_hash`.
    /// - An accepted heartbeat records `last_seen_at = now` and
    ///   `last_sent_at = hb.sent_at`.
    /// - A heartbeat from the current instance clears a `leaving` flag
    ///   (stopped → alive) but does not clear `conflict`; only
    ///   [`Store::resolve_conflict`] does.
    /// - A heartbeat from a new instance supersedes the current one and
    ///   clears any flag: the previous instance becomes
    ///   `superseded_instance_id` with `superseded_last_seen_at` set to its
    ///   last `last_seen_at`.
    /// - A heartbeat from the superseded instance whose
    ///   `superseded_last_seen_at` is within `ttl` of `now` sets the lease
    ///   flag to `LeaseFlag::Conflict` without changing the current instance.
    ///   A heartbeat from a superseded instance after that window is ignored.
    pub fn heartbeat(
        &self,
        reporter: &ReporterId,
        hb: &Heartbeat,
        now: Timestamp,
        ttl: time::Duration,
    ) -> Result<HeartbeatReply, StoreError> {
        let mut conn = lock_connection(&self.conn)?;
        let transaction = conn.transaction()?;
        let stored_hash: Option<String> = transaction
            .query_row(
                SELECT_REPORT_HASH_SQL,
                params![reporter.0.as_str()],
                |row| row.get(SELECT_REPORT_HASH_COLUMN),
            )
            .optional()?;
        let want_snapshot = stored_hash.as_deref() != Some(hb.snapshot_hash.as_str());
        let row = match select_lease_row(&transaction, reporter)? {
            Some(row) => apply_heartbeat(row, hb, now, ttl),
            None => LeaseRow {
                reporter: reporter.clone(),
                instance_id: hb.instance_id,
                superseded_instance_id: None,
                superseded_last_seen_at: None,
                last_seen_at: now,
                last_sent_at: hb.sent_at,
                state_flag: LeaseFlag::None,
                server_epoch: DEFAULT_SERVER_EPOCH,
            },
        };
        upsert_lease_row(&transaction, &row)?;
        transaction.commit()?;
        Ok(HeartbeatReply { want_snapshot })
    }

    /// Marks the lease as `Leaving` (planned shutdown → `stopped`).
    ///
    /// Applies only when `instance_id` equals the lease's current instance
    /// and no conflict is unresolved; otherwise it is a no-op. `now` is
    /// reserved for recording when the goodbye was received; it does not
    /// renew `last_seen_at`.
    pub fn leaving(
        &self,
        reporter: &ReporterId,
        instance_id: Uuid,
        now: Timestamp,
    ) -> Result<(), StoreError> {
        let _ = now;
        let mut conn = lock_connection(&self.conn)?;
        let transaction = conn.transaction()?;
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

    /// Resolves a `Conflict` lease by accepting `keep` as the owner.
    ///
    /// `keep` must be the current or the superseded instance; otherwise
    /// [`StoreError::UnknownInstance`] is returned. Clears the conflict flag
    /// and the superseded fields. When `keep` is the superseded instance its
    /// `superseded_last_seen_at` becomes `last_seen_at` (this method takes no
    /// `now`, so it never reads the clock).
    pub fn resolve_conflict(&self, reporter: &ReporterId, keep: Uuid) -> Result<(), StoreError> {
        let mut conn = lock_connection(&self.conn)?;
        let transaction = conn.transaction()?;
        let Some(row) = select_lease_row(&transaction, reporter)? else {
            return Err(StoreError::UnknownInstance {
                reporter: reporter.clone(),
                instance_id: keep,
            });
        };
        let row = match instance_role(&row, keep) {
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
    /// `host_reporter`'s VM child `local_id`, recorded at `now`.
    ///
    /// A VM reporter has at most one link; linking again replaces it.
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
        let conn = lock_connection(&self.conn)?;
        conn.execute(UPSERT_IDENTITY_LINK_SQL, named.to_slice().as_slice())?;
        Ok(())
    }

    /// Reverses a stored identity decision for `vm_reporter` (no-op if none).
    pub fn unlink(&self, vm_reporter: &ReporterId) -> Result<(), StoreError> {
        let conn = lock_connection(&self.conn)?;
        conn.execute(DELETE_IDENTITY_LINK_SQL, params![vm_reporter.0.as_str()])?;
        Ok(())
    }

    /// Reads every stored report, lease and identity link in one transaction.
    ///
    /// Returns `Err` when the transaction, the reports or the links cannot be
    /// read: those are real storage failures the server must not disguise as
    /// an empty map. A failure that affects only leases (for example a
    /// corrupt lease row) is reported as `Inputs { leases: None, .. }`, so
    /// `build_graph` marks agents `unknown` rather than `lost`, while the
    /// reports and links still load. `Some(vec![])` means no leases exist.
    pub fn load(&self) -> Result<Inputs, StoreError> {
        let mut conn = lock_connection(&self.conn)?;
        let transaction = conn.transaction()?;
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

    /// Writes a consistent copy of the database to `path` with `VACUUM INTO`.
    ///
    /// Refuses an existing target with [`StoreError::BackupExists`].
    pub fn backup(&self, path: &Path) -> Result<(), StoreError> {
        if path.exists() {
            return Err(StoreError::BackupExists(path.to_path_buf()));
        }
        let conn = lock_connection(&self.conn)?;
        let target = path.to_string_lossy();
        conn.execute(VACUUM_INTO_SQL, params![target.as_ref()])?;
        Ok(())
    }
}

/// The ordered schema migrations embedded in the binary.
fn migrations() -> Migrations<'static> {
    Migrations::new(vec![M::up(MIGRATIONS_SQL)])
}

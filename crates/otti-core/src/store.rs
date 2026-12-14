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
use std::sync::Mutex;

use otti_api::{Heartbeat, HeartbeatReply, Report, ReporterId, Timestamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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

impl Store {
    /// Opens (or creates) the database at `path`, enables WAL and foreign
    /// keys, and migrates the schema to the latest version.
    pub fn open(path: &Path) -> Result<Store, StoreError> {
        let _ = (path, migrations());
        todo!()
    }

    /// Opens a fresh in-memory database with the latest schema, for tests.
    ///
    /// SQLite ignores WAL for in-memory databases; everything else matches
    /// [`Store::open`].
    pub fn open_in_memory() -> Result<Store, StoreError> {
        let _ = migrations();
        todo!()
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
        let _ = (self, reporter, report, now);
        todo!()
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
        let _ = (self, reporter, hb, now, ttl);
        todo!()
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
        let _ = (self, reporter, instance_id, now);
        todo!()
    }

    /// Resolves a `Conflict` lease by accepting `keep` as the owner.
    ///
    /// `keep` must be the current or the superseded instance; otherwise
    /// [`StoreError::UnknownInstance`] is returned. Clears the conflict flag
    /// and the superseded fields. When `keep` is the superseded instance its
    /// `superseded_last_seen_at` becomes `last_seen_at` (this method takes no
    /// `now`, so it never reads the clock).
    pub fn resolve_conflict(&self, reporter: &ReporterId, keep: Uuid) -> Result<(), StoreError> {
        let _ = (self, reporter, keep);
        todo!()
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
        let _ = (self, vm_reporter, host_reporter, local_id, now);
        todo!()
    }

    /// Reverses a stored identity decision for `vm_reporter` (no-op if none).
    pub fn unlink(&self, vm_reporter: &ReporterId) -> Result<(), StoreError> {
        let _ = (self, vm_reporter);
        todo!()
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
        let _ = &self.conn;
        let _ = serde_json::to_string::<Report>;
        let _ = serde_rusqlite::from_rows::<Lease>;
        todo!()
    }

    /// Writes a consistent copy of the database to `path` with `VACUUM INTO`.
    ///
    /// Refuses an existing target with [`StoreError::BackupExists`].
    pub fn backup(&self, path: &Path) -> Result<(), StoreError> {
        let _ = (self, path);
        let _ = rusqlite::Connection::open_in_memory;
        todo!()
    }
}

/// The ordered schema migrations embedded in the binary.
fn migrations() -> rusqlite_migration::Migrations<'static> {
    let _sql = include_str!("../migrations/0001_init.sql");
    let _ = rusqlite_migration::M::up(_sql);
    todo!()
}

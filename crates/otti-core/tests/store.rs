//! Store fixtures from Otti M1 (#100 step 11). Synthetic names only.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use otti_api::{
    Child, Heartbeat, NativeService, REPORT_FORMAT, Report, ReporterId, Subject, SubjectKind,
    Timestamp, VmChild, snapshot_hash,
};
use otti_core::store::{IdentityLink, Lease, LeaseFlag, Store, StoreError, StoredReport};
use time::Duration;
use uuid::Uuid;

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A temporary path removed (with SQLite WAL/SHM siblings) on drop.
struct TempPath(PathBuf);

impl TempPath {
    fn new(label: &str) -> Self {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let mut path = std::env::temp_dir();
        path.push(format!(
            "otti-store-{}-{n}-{label}.sqlite",
            std::process::id()
        ));
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempPath {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm"] {
            let mut p = self.0.as_os_str().to_os_string();
            p.push(suffix);
            let _ = std::fs::remove_file(PathBuf::from(p));
        }
    }
}

fn ts(secs: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + Duration::seconds(secs))
}

fn reporter(name: &str) -> ReporterId {
    ReporterId(name.to_owned())
}

fn report(instance_id: Uuid, name: &str) -> Report {
    Report {
        format: REPORT_FORMAT,
        instance_id,
        seq: 1,
        sent_at: ts(900),
        ttl_s: None,
        subject: Subject {
            name: name.to_owned(),
            kind: SubjectKind::Machine,
            identity_weak: false,
            system_uuid: None,
            macs: vec!["02:00:00:aa:bb:01".to_owned()],
            labels: BTreeMap::new(),
            services: vec![NativeService {
                name: "sshd".to_owned(),
                labels: BTreeMap::new(),
            }],
        },
        children: vec![Child::Vm(VmChild {
            local_id: "vm-a1".to_owned(),
            name: "vm-a1".to_owned(),
            running: true,
            system_uuid: None,
            macs: vec!["02:00:00:aa:bb:02".to_owned()],
        })],
    }
}

fn heartbeat(instance_id: Uuid, hash: &str, sent_at: Timestamp) -> Heartbeat {
    Heartbeat {
        instance_id,
        seq: 1,
        snapshot_hash: hash.to_owned(),
        sent_at,
    }
}

fn ttl() -> Duration {
    Duration::seconds(45)
}

#[test]
fn migrates_from_empty_to_user_version_1() {
    let db = TempPath::new("migrate");
    let store = Store::open(db.path()).unwrap();
    drop(store);

    let conn = rusqlite::Connection::open(db.path()).unwrap();
    let version: i32 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 1);
    for table in ["reporters", "reports", "leases", "identity_links", "meta"] {
        let count: i32 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1, "missing table {table}");
    }
    drop(conn);

    // Reopening an up-to-date database is a no-op.
    Store::open(db.path()).unwrap();
    Store::open_in_memory().unwrap();
}

#[test]
fn reports_and_reporters_round_trip() {
    let db = TempPath::new("reports");
    let store = Store::open(db.path()).unwrap();
    let host = reporter("host-a");
    let instance = Uuid::new_v4();
    let first = report(instance, "host-a");
    let now = ts(1_000);

    store.put_report(&host, &first, now).unwrap();

    let inputs = store.load().unwrap();
    assert_eq!(
        inputs.reports,
        vec![StoredReport {
            reporter: host.clone(),
            report: first.clone(),
            hash: snapshot_hash(&first),
            received_at: now,
        }]
    );

    // Replacing the report keeps one row per reporter and updates the name.
    let mut second = report(instance, "host-renamed");
    second.children.clear();
    let later = ts(1_100);
    store.put_report(&host, &second, later).unwrap();
    let inputs = store.load().unwrap();
    assert_eq!(inputs.reports.len(), 1);
    assert_eq!(inputs.reports[0].report, second);
    assert_eq!(inputs.reports[0].received_at, later);

    let conn = rusqlite::Connection::open(db.path()).unwrap();
    let (identity_hash, name): (String, String) = conn
        .query_row(
            "SELECT identity_hash, name FROM reporters WHERE reporter = ?1",
            ["host-a"],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(identity_hash, "host-a");
    assert_eq!(name, "host-renamed");
}

#[test]
fn put_report_rejects_unknown_format() {
    let store = Store::open_in_memory().unwrap();
    let mut bad = report(Uuid::new_v4(), "host-a");
    bad.format = REPORT_FORMAT + 1;
    let err = store
        .put_report(&reporter("host-a"), &bad, ts(1_000))
        .unwrap_err();
    assert!(matches!(
        err,
        StoreError::UnsupportedFormat {
            got: 2,
            expected: 1
        }
    ));
}

#[test]
fn heartbeat_wants_snapshot_when_missing_or_hash_differs() {
    let store = Store::open_in_memory().unwrap();
    let host = reporter("host-a");
    let instance = Uuid::new_v4();

    let reply = store
        .heartbeat(
            &host,
            &heartbeat(instance, "hash-a", ts(990)),
            ts(1_000),
            ttl(),
        )
        .unwrap();
    assert!(reply.want_snapshot, "no report stored");

    let snapshot = report(instance, "host-a");
    let hash = snapshot_hash(&snapshot);
    store.put_report(&host, &snapshot, ts(1_001)).unwrap();

    let reply = store
        .heartbeat(
            &host,
            &heartbeat(instance, &hash, ts(1_010)),
            ts(1_020),
            ttl(),
        )
        .unwrap();
    assert!(!reply.want_snapshot, "matching hash");

    let reply = store
        .heartbeat(
            &host,
            &heartbeat(instance, "other-hash", ts(1_030)),
            ts(1_040),
            ttl(),
        )
        .unwrap();
    assert!(reply.want_snapshot, "different hash");
}

#[test]
fn heartbeat_round_trip_and_instance_supersede_conflict_resolve() {
    let store = Store::open_in_memory().unwrap();
    let host = reporter("host-a");
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let t0 = ts(1_000);

    // First heartbeat creates the lease.
    store
        .heartbeat(&host, &heartbeat(a, "h", t0), t0, ttl())
        .unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(
        leases,
        vec![Lease {
            reporter: host.clone(),
            instance_id: a,
            last_seen_at: t0,
            last_sent_at: t0,
            flag: LeaseFlag::None,
        }]
    );

    // A new instance supersedes a: no conflict.
    let t1 = ts(1_010);
    store
        .heartbeat(&host, &heartbeat(b, "h", t1), t1, ttl())
        .unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].instance_id, b);
    assert_eq!(leases[0].last_seen_at, t1);
    assert_eq!(leases[0].flag, LeaseFlag::None);

    // The superseded instance heartbeats within the TTL -> conflict.
    let t2 = ts(1_020);
    store
        .heartbeat(&host, &heartbeat(a, "h", t2), t2, ttl())
        .unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].instance_id, b, "current owner unchanged");
    assert_eq!(leases[0].flag, LeaseFlag::Conflict);

    // Resolving in favour of the current instance clears the conflict.
    store.resolve_conflict(&host, b).unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].instance_id, b);
    assert_eq!(leases[0].flag, LeaseFlag::None);

    // An instance that is neither current nor superseded is rejected.
    let unknown = Uuid::new_v4();
    let err = store.resolve_conflict(&host, unknown).unwrap_err();
    assert!(matches!(err, StoreError::UnknownInstance { .. }));
}

#[test]
fn superseded_heartbeat_after_ttl_is_ignored() {
    let store = Store::open_in_memory().unwrap();
    let host = reporter("host-a");
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let t0 = ts(1_000);

    store
        .heartbeat(&host, &heartbeat(a, "h", t0), t0, ttl())
        .unwrap();
    store
        .heartbeat(&host, &heartbeat(b, "h", t0), t0, ttl())
        .unwrap();
    let late = ts(1_000 + 46);
    store
        .heartbeat(&host, &heartbeat(a, "h", late), late, ttl())
        .unwrap();

    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].instance_id, b);
    assert_eq!(leases[0].flag, LeaseFlag::None);
}

#[test]
fn leaving_only_applies_to_the_current_instance() {
    let store = Store::open_in_memory().unwrap();
    let host = reporter("host-a");
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let t0 = ts(1_000);

    store
        .heartbeat(&host, &heartbeat(a, "h", t0), t0, ttl())
        .unwrap();
    store
        .heartbeat(&host, &heartbeat(b, "h", t0), t0, ttl())
        .unwrap();

    store.leaving(&host, a, ts(1_005)).unwrap();
    assert_eq!(
        store.load().unwrap().leases.unwrap()[0].flag,
        LeaseFlag::None,
        "stale instance must not stop the lease"
    );

    store.leaving(&host, b, ts(1_006)).unwrap();
    assert_eq!(
        store.load().unwrap().leases.unwrap()[0].flag,
        LeaseFlag::Leaving
    );

    // A heartbeat from the current instance resumes an alive lease.
    let t1 = ts(1_010);
    store
        .heartbeat(&host, &heartbeat(b, "h", t1), t1, ttl())
        .unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].flag, LeaseFlag::None);
    assert_eq!(leases[0].last_seen_at, t1);
}

#[test]
fn identity_links_round_trip_and_unlink() {
    let store = Store::open_in_memory().unwrap();
    let vm = reporter("vm-a1");
    let host = reporter("host-a");
    let now = ts(1_000);

    store.link(&vm, &host, "vm-a1", now).unwrap();
    assert_eq!(
        store.load().unwrap().links,
        vec![IdentityLink {
            vm_reporter: vm.clone(),
            host_reporter: host.clone(),
            local_id: "vm-a1".to_owned(),
            decided_at: now,
        }]
    );

    let later = ts(1_100);
    store.link(&vm, &host, "vm-a2", later).unwrap();
    let links = store.load().unwrap().links;
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].local_id, "vm-a2");
    assert_eq!(links[0].decided_at, later);

    store.unlink(&vm).unwrap();
    assert!(store.load().unwrap().links.is_empty());
    store.unlink(&vm).unwrap();
}

#[test]
fn meta_table_round_trips() {
    let db = TempPath::new("meta");
    let store = Store::open(db.path()).unwrap();
    let conn = rusqlite::Connection::open(db.path()).unwrap();
    conn.execute(
        "INSERT INTO meta (key, value) VALUES (?1, ?2)",
        ["schema", "1"],
    )
    .unwrap();
    let value: String = conn
        .query_row("SELECT value FROM meta WHERE key = 'schema'", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(value, "1");
    drop(conn);
    drop(store);
}

#[test]
fn load_reports_unreadable_leases_as_none() {
    let db = TempPath::new("bad-lease");
    let store = Store::open(db.path()).unwrap();
    let host = reporter("host-a");
    let now = ts(1_000);
    store
        .put_report(&host, &report(Uuid::new_v4(), "host-a"), now)
        .unwrap();

    let conn = rusqlite::Connection::open(db.path()).unwrap();
    conn.execute(
        "INSERT INTO leases (reporter, instance_id, last_seen_at, last_sent_at, state_flag)
         VALUES ('host-a', 'not-a-uuid', 'not-a-time', 'not-a-time', 'none')",
        [],
    )
    .unwrap();
    drop(conn);

    let inputs = store.load().unwrap();
    assert!(inputs.leases.is_none());
    assert_eq!(inputs.reports.len(), 1);
}

#[test]
fn backup_opens_as_a_valid_database() {
    let db = TempPath::new("source");
    let target = TempPath::new("backup");
    let store = Store::open(db.path()).unwrap();
    let host = reporter("host-a");
    let instance = Uuid::new_v4();
    let now = ts(1_000);
    store
        .put_report(&host, &report(instance, "host-a"), now)
        .unwrap();
    store
        .heartbeat(&host, &heartbeat(instance, "h", now), now, ttl())
        .unwrap();

    store.backup(target.path()).unwrap();
    let conn = rusqlite::Connection::open(target.path()).unwrap();
    let integrity: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, "ok");
    let reports: i64 = conn
        .query_row("SELECT count(*) FROM reports", [], |row| row.get(0))
        .unwrap();
    assert_eq!(reports, 1);
    drop(conn);

    let err = store.backup(target.path()).unwrap_err();
    assert!(matches!(err, StoreError::BackupExists(_)));
}

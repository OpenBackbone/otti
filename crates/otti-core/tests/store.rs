//! Store fixtures from Otti M1 (#100 step 11). Synthetic names only.

mod common;

use std::path::PathBuf;

use common::constant::*;
use otti_api::{Heartbeat, REPORT_FORMAT, Report, ReporterId, Timestamp, snapshot_hash};
use otti_core::constant::{DEFAULT_HEARTBEAT_TTL_S, SCHEMA_VERSION, SQLITE_FILE_SUFFIXES, TABLES};
use otti_core::store::{IdentityLink, Lease, LeaseFlag, Store, StoreError, StoredReport};
use tempfile::TempDir;
use time::Duration;
use uuid::Uuid;

const REPORT: &str = include_str!("data/report.json");

fn temp_db() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("create temp dir");
    let path = dir.path().join(DB_FILE_NAME);
    (dir, path)
}

fn ts(secs: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + Duration::seconds(secs))
}

fn reporter(name: &str) -> ReporterId {
    ReporterId(name.to_owned())
}

fn report(instance_id: Uuid, name: &str) -> Report {
    let mut report: Report = serde_json::from_str(REPORT).expect("valid report fixture");
    report.instance_id = instance_id;
    report.subject.name = name.to_owned();
    report
}

fn heartbeat(instance_id: Uuid, hash: &str, sent_at: Timestamp) -> Heartbeat {
    Heartbeat {
        instance_id,
        seq: HEARTBEAT_SEQ,
        snapshot_hash: hash.to_owned(),
        sent_at,
    }
}

fn ttl() -> Duration {
    Duration::seconds(DEFAULT_HEARTBEAT_TTL_S.into())
}

#[test]
fn migrates_from_empty_to_user_version_1() {
    let (_dir, db) = temp_db();
    let store = Store::open(&db).unwrap();
    drop(store);

    let conn = rusqlite::Connection::open(&db).unwrap();
    let version: i32 = conn
        .query_row(PRAGMA_USER_VERSION_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    for table in TABLES {
        let count: i32 = conn
            .query_row(TABLE_EXISTS_SQL, [table], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1, "missing table {table}");
    }
    drop(conn);

    // Reopening an up-to-date database is a no-op.
    Store::open(&db).unwrap();
    Store::open_in_memory().unwrap();
}

#[test]
fn reports_and_reporters_round_trip() {
    let (_dir, db) = temp_db();
    let store = Store::open(&db).unwrap();
    let host = reporter(HOST_A);
    let instance = Uuid::new_v4();
    let first = report(instance, HOST_A);
    let now = ts(T0_S);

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
    let mut second = report(instance, HOST_RENAMED);
    second.children.clear();
    let later = ts(T_LATER_S);
    store.put_report(&host, &second, later).unwrap();
    let inputs = store.load().unwrap();
    assert_eq!(inputs.reports.len(), 1);
    assert_eq!(inputs.reports[0].report, second);
    assert_eq!(inputs.reports[0].received_at, later);

    let conn = rusqlite::Connection::open(&db).unwrap();
    let (identity_hash, name): (String, String) = conn
        .query_row(SELECT_REPORTER_SQL, [HOST_A], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(identity_hash, HOST_A);
    assert_eq!(name, HOST_RENAMED);
}

#[test]
fn put_report_rejects_unknown_format() {
    let store = Store::open_in_memory().unwrap();
    let mut bad = report(Uuid::new_v4(), HOST_A);
    bad.format = UNSUPPORTED_FORMAT;
    let err = store
        .put_report(&reporter(HOST_A), &bad, ts(T0_S))
        .unwrap_err();
    assert!(matches!(
        err,
        StoreError::UnsupportedFormat {
            got: UNSUPPORTED_FORMAT,
            expected: REPORT_FORMAT
        }
    ));
}

#[test]
fn heartbeat_wants_snapshot_when_missing_or_hash_differs() {
    let store = Store::open_in_memory().unwrap();
    let host = reporter(HOST_A);
    let instance = Uuid::new_v4();

    let reply = store
        .heartbeat(
            &host,
            &heartbeat(instance, HASH_A, ts(T_SKEW_S)),
            ts(T0_S),
            ttl(),
        )
        .unwrap();
    assert!(reply.want_snapshot, "no report stored");

    let snapshot = report(instance, HOST_A);
    let hash = snapshot_hash(&snapshot);
    store
        .put_report(&host, &snapshot, ts(T_ONE_S_LATER_S))
        .unwrap();

    let reply = store
        .heartbeat(
            &host,
            &heartbeat(instance, &hash, ts(T_HEARTBEAT_LATER_S)),
            ts(T_HEARTBEAT_LATER_S),
            ttl(),
        )
        .unwrap();
    assert!(!reply.want_snapshot, "matching hash");

    let reply = store
        .heartbeat(
            &host,
            &heartbeat(instance, HASH_OTHER, ts(T_HASH_OTHER_SENT_S)),
            ts(T_HASH_OTHER_NOW_S),
            ttl(),
        )
        .unwrap();
    assert!(reply.want_snapshot, "different hash");
}

#[test]
fn heartbeat_round_trip_and_instance_supersede_conflict_resolve() {
    let store = Store::open_in_memory().unwrap();
    let host = reporter(HOST_A);
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let t0 = ts(T0_S);

    // First heartbeat creates the lease.
    store
        .heartbeat(&host, &heartbeat(a, HASH_STORED, t0), t0, ttl())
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
    let t1 = ts(T_HEARTBEAT_LATER_S);
    store
        .heartbeat(&host, &heartbeat(b, HASH_STORED, t1), t1, ttl())
        .unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].instance_id, b);
    assert_eq!(leases[0].last_seen_at, t1);
    assert_eq!(leases[0].flag, LeaseFlag::None);

    // The superseded instance heartbeats within the TTL -> conflict.
    let t2 = ts(T_CONFLICT_S);
    store
        .heartbeat(&host, &heartbeat(a, HASH_STORED, t2), t2, ttl())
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
    let host = reporter(HOST_A);
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let t0 = ts(T0_S);

    store
        .heartbeat(&host, &heartbeat(a, HASH_STORED, t0), t0, ttl())
        .unwrap();
    store
        .heartbeat(&host, &heartbeat(b, HASH_STORED, t0), t0, ttl())
        .unwrap();
    let late = ts(T_AFTER_TTL_S);
    store
        .heartbeat(&host, &heartbeat(a, HASH_STORED, late), late, ttl())
        .unwrap();

    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].instance_id, b);
    assert_eq!(leases[0].flag, LeaseFlag::None);
}

#[test]
fn leaving_only_applies_to_the_current_instance() {
    let store = Store::open_in_memory().unwrap();
    let host = reporter(HOST_A);
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let t0 = ts(T0_S);

    store
        .heartbeat(&host, &heartbeat(a, HASH_STORED, t0), t0, ttl())
        .unwrap();
    store
        .heartbeat(&host, &heartbeat(b, HASH_STORED, t0), t0, ttl())
        .unwrap();

    store.leaving(&host, a, ts(T_STALE_LEAVING_S)).unwrap();
    assert_eq!(
        store.load().unwrap().leases.unwrap()[0].flag,
        LeaseFlag::None,
        "stale instance must not stop the lease"
    );

    store.leaving(&host, b, ts(T_CURRENT_LEAVING_S)).unwrap();
    assert_eq!(
        store.load().unwrap().leases.unwrap()[0].flag,
        LeaseFlag::Leaving
    );

    // A heartbeat from the current instance resumes an alive lease.
    let t1 = ts(T_HEARTBEAT_LATER_S);
    store
        .heartbeat(&host, &heartbeat(b, HASH_STORED, t1), t1, ttl())
        .unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].flag, LeaseFlag::None);
    assert_eq!(leases[0].last_seen_at, t1);
}

#[test]
fn identity_links_round_trip_and_unlink() {
    let store = Store::open_in_memory().unwrap();
    let vm = reporter(VM_A1);
    let host = reporter(HOST_A);
    let now = ts(T0_S);

    store.link(&vm, &host, VM_A1, now).unwrap();
    assert_eq!(
        store.load().unwrap().links,
        vec![IdentityLink {
            vm_reporter: vm.clone(),
            host_reporter: host.clone(),
            local_id: VM_A1.to_owned(),
            decided_at: now,
        }]
    );

    let later = ts(T_LATER_S);
    store.link(&vm, &host, VM_A2, later).unwrap();
    let links = store.load().unwrap().links;
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].local_id, VM_A2);
    assert_eq!(links[0].decided_at, later);

    store.unlink(&vm).unwrap();
    assert!(store.load().unwrap().links.is_empty());
    store.unlink(&vm).unwrap();
}

#[test]
fn meta_table_round_trips() {
    let (_dir, db) = temp_db();
    let store = Store::open(&db).unwrap();
    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.execute(INSERT_META_SQL, [META_KEY, META_VALUE])
        .unwrap();
    let value: String = conn
        .query_row(SELECT_META_VALUE_SQL, [META_KEY], |row| row.get(0))
        .unwrap();
    assert_eq!(value, META_VALUE);
    drop(conn);
    drop(store);
}

#[test]
fn load_reports_unreadable_leases_as_none() {
    let (_dir, db) = temp_db();
    let store = Store::open(&db).unwrap();
    let host = reporter(HOST_A);
    let now = ts(T0_S);
    store
        .put_report(&host, &report(Uuid::new_v4(), HOST_A), now)
        .unwrap();

    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.execute(INSERT_UNREADABLE_LEASE_SQL, [HOST_A]).unwrap();
    drop(conn);

    let inputs = store.load().unwrap();
    assert!(inputs.leases.is_none());
    assert_eq!(inputs.reports.len(), 1);
}

#[test]
fn backup_opens_as_a_valid_database() {
    let (_source_dir, db) = temp_db();
    let (_target_dir, target) = temp_db();
    let store = Store::open(&db).unwrap();
    let host = reporter(HOST_A);
    let instance = Uuid::new_v4();
    let now = ts(T0_S);
    store
        .put_report(&host, &report(instance, HOST_A), now)
        .unwrap();
    store
        .heartbeat(&host, &heartbeat(instance, HASH_STORED, now), now, ttl())
        .unwrap();

    store.backup(&target).unwrap();
    for suffix in SQLITE_FILE_SUFFIXES {
        if suffix.is_empty() {
            continue;
        }
        let mut sidecar = target.as_os_str().to_os_string();
        sidecar.push(suffix);
        assert!(
            !PathBuf::from(sidecar).exists(),
            "backup must not leave {suffix} next to the target"
        );
    }
    let conn = rusqlite::Connection::open(&target).unwrap();
    let integrity: String = conn
        .query_row(PRAGMA_INTEGRITY_CHECK_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, INTEGRITY_OK);
    let reports: i64 = conn
        .query_row(COUNT_REPORTS_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(reports, 1);
    drop(conn);

    let err = store.backup(&target).unwrap_err();
    assert!(matches!(err, StoreError::BackupExists(_)));
}

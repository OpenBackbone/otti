//! Store fixtures from Otti M1 (#100 step 11). Synthetic names only.

mod common;

use std::path::PathBuf;

use common::constant::*;
use otti_api::{Heartbeat, REPORT_FORMAT, Report, ReporterId, Timestamp, compute_snapshot_hash};
use otti_core::config::Config;
use otti_core::constant::{
    DEFAULT_MAX_METADATA_BYTES, INSERT_META_VALUE_SQL, MIGRATIONS_SQL, PRAGMA_USER_VERSION,
    SCHEMA_VERSION, SELECT_META_VALUE_SQL, SQLITE_FILE_SUFFIXES, TABLES, TOKENS_MIGRATION_SQL,
    TOKENS_SCHEMA_VERSION,
};
use otti_core::store::{IdentityLink, Lease, LeaseFlag, Store, StoreError, StoredReport};
use tempfile::TempDir;
use time::Duration;
use uuid::Uuid;

fn create_temp_database() -> (TempDir, PathBuf) {
    let directory = tempfile::tempdir().expect("create temp dir");
    let path = directory.path().join(DB_FILE_NAME);
    (directory, path)
}

fn build_timestamp(seconds: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + Duration::seconds(seconds))
}

fn build_reporter_id(name: &str) -> ReporterId {
    ReporterId(name.to_owned())
}

fn build_report(instance_id: Uuid, name: &str) -> Report {
    let mut report: Report = serde_json::from_str(REPORT_JSON).expect("valid report fixture");
    report.instance_id = instance_id;
    report.subject.name = name.to_owned();
    report
}

fn build_heartbeat(instance_id: Uuid, hash: &str, sent_at: Timestamp) -> Heartbeat {
    Heartbeat {
        instance_id,
        sequence: HEARTBEAT_SEQUENCE,
        snapshot_hash: hash.to_owned(),
        sent_at,
    }
}

#[test]
fn migrates_from_empty_to_latest_schema() {
    let (_directory, database) = create_temp_database();
    let store = Store::open(&database).unwrap();
    drop(store);

    let connection = rusqlite::Connection::open(&database).unwrap();
    let version: i32 = connection
        .query_row(PRAGMA_USER_VERSION_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    for table in TABLES {
        let count: i32 = connection
            .query_row(TABLE_EXISTS_SQL, [table], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1, "missing table {table}");
    }
    drop(connection);

    Store::open(&database).unwrap();
    Store::open_in_memory().unwrap();
}

#[test]
fn open_refuses_future_schema_version_without_modifying_database() {
    let (_directory, database) = create_temp_database();
    let store = Store::open(&database).unwrap();
    let host = build_reporter_id(HOST_A);
    let now = build_timestamp(T0_SECONDS);
    store
        .put_report(&host, &build_report(Uuid::new_v4(), HOST_A), now)
        .unwrap();
    drop(store);

    let connection = rusqlite::Connection::open(&database).unwrap();
    connection
        .pragma_update(None, PRAGMA_USER_VERSION, FUTURE_SCHEMA_VERSION)
        .unwrap();
    drop(connection);

    let error = Store::open(&database)
        .err()
        .expect("future schema version is refused");
    assert!(matches!(error, StoreError::Migration(_)));

    let connection = rusqlite::Connection::open(&database).unwrap();
    let version: i32 = connection
        .query_row(PRAGMA_USER_VERSION_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, FUTURE_SCHEMA_VERSION);
    for table in TABLES {
        let count: i32 = connection
            .query_row(TABLE_EXISTS_SQL, [table], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1, "missing table {table}");
    }
    let reports: i64 = connection
        .query_row(COUNT_REPORTS_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(reports, 1);
}

#[test]
fn reports_and_reporters_round_trip() {
    let (_directory, database) = create_temp_database();
    let store = Store::open(&database).unwrap();
    let host = build_reporter_id(HOST_A);
    let instance = Uuid::new_v4();
    let first = build_report(instance, HOST_A);
    let now = build_timestamp(T0_SECONDS);

    store.put_report(&host, &first, now).unwrap();

    let inputs = store.load().unwrap();
    assert_eq!(
        inputs.reports,
        vec![StoredReport {
            reporter: host.clone(),
            report: first.clone(),
            hash: compute_snapshot_hash(&first),
            received_at: now,
        }]
    );

    let mut second = build_report(instance, HOST_RENAMED);
    second.children.clear();
    let later = build_timestamp(T_LATER_SECONDS);
    store.put_report(&host, &second, later).unwrap();
    let inputs = store.load().unwrap();
    assert_eq!(inputs.reports.len(), 1);
    assert_eq!(inputs.reports[0].report, second);
    assert_eq!(inputs.reports[0].received_at, later);

    let connection = rusqlite::Connection::open(&database).unwrap();
    let (identity_hash, name): (String, String) = connection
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
    let mut invalid_report = build_report(Uuid::new_v4(), HOST_A);
    invalid_report.format = UNSUPPORTED_FORMAT;
    let error = store
        .put_report(
            &build_reporter_id(HOST_A),
            &invalid_report,
            build_timestamp(T0_SECONDS),
        )
        .unwrap_err();
    assert!(matches!(
        error,
        StoreError::UnsupportedFormat {
            got: UNSUPPORTED_FORMAT,
            expected: REPORT_FORMAT
        }
    ));
}

#[test]
fn put_report_rejects_oversized_metadata() {
    let store = Store::open_in_memory().unwrap();
    let report: Report =
        serde_json::from_str(OVERSIZED_METADATA_REPORT_JSON).expect("valid oversized report");
    let error = store
        .put_report(
            &build_reporter_id(HOST_A),
            &report,
            build_timestamp(T0_SECONDS),
        )
        .unwrap_err();
    assert!(matches!(
        error,
        StoreError::MetadataTooLarge { key, max_bytes }
            if key == HOST_A && max_bytes == DEFAULT_MAX_METADATA_BYTES
    ));
}

#[test]
fn put_report_rejects_oversized_label_declared_metadata() {
    let store = Store::open_in_memory().unwrap();
    let report: Report = serde_json::from_str(OVERSIZED_DECLARED_METADATA_REPORT_JSON)
        .expect("valid oversized declared metadata report");
    assert!(report.subject.metadata.is_empty());
    let error = store
        .put_report(
            &build_reporter_id(HOST_A),
            &report,
            build_timestamp(T0_SECONDS),
        )
        .unwrap_err();
    assert!(matches!(
        error,
        StoreError::MetadataTooLarge { key, max_bytes }
            if key == HOST_A && max_bytes == DEFAULT_MAX_METADATA_BYTES
    ));
}

#[test]
fn put_report_uses_configured_metadata_limit() {
    let config = Config {
        max_metadata_bytes: TINY_METADATA_LIMIT_BYTES,
        ..Config::default()
    };
    let store = Store::open_in_memory_with_config(config).unwrap();
    let report = build_report(Uuid::new_v4(), HOST_A);
    let error = store
        .put_report(
            &build_reporter_id(HOST_A),
            &report,
            build_timestamp(T0_SECONDS),
        )
        .unwrap_err();
    assert!(matches!(
        error,
        StoreError::MetadataTooLarge { max_bytes, .. } if max_bytes == TINY_METADATA_LIMIT_BYTES
    ));
}

#[test]
fn heartbeat_wants_snapshot_when_missing_or_hash_differs() {
    let store = Store::open_in_memory().unwrap();
    let host = build_reporter_id(HOST_A);
    let instance = Uuid::new_v4();

    let reply = store
        .record_heartbeat(
            &host,
            &build_heartbeat(instance, HASH_A, build_timestamp(T_SKEW_SECONDS)),
            build_timestamp(T0_SECONDS),
        )
        .unwrap();
    assert!(reply.want_snapshot, "no report stored");

    let snapshot = build_report(instance, HOST_A);
    let hash = compute_snapshot_hash(&snapshot);
    store
        .put_report(
            &host,
            &snapshot,
            build_timestamp(T_ONE_SECOND_LATER_SECONDS),
        )
        .unwrap();

    let reply = store
        .record_heartbeat(
            &host,
            &build_heartbeat(instance, &hash, build_timestamp(T_HEARTBEAT_LATER_SECONDS)),
            build_timestamp(T_HEARTBEAT_LATER_SECONDS),
        )
        .unwrap();
    assert!(!reply.want_snapshot, "matching hash");

    let reply = store
        .record_heartbeat(
            &host,
            &build_heartbeat(
                instance,
                HASH_OTHER,
                build_timestamp(T_HASH_OTHER_SENT_SECONDS),
            ),
            build_timestamp(T_HASH_OTHER_NOW_SECONDS),
        )
        .unwrap();
    assert!(reply.want_snapshot, "different hash");
}

#[test]
fn heartbeat_round_trip_and_instance_supersede_conflict_resolve() {
    let store = Store::open_in_memory().unwrap();
    let host = build_reporter_id(HOST_A);
    let first_instance = Uuid::new_v4();
    let second_instance = Uuid::new_v4();
    let initial_time = build_timestamp(T0_SECONDS);

    store
        .record_heartbeat(
            &host,
            &build_heartbeat(first_instance, HASH_STORED, initial_time),
            initial_time,
        )
        .unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(
        leases,
        vec![Lease {
            reporter: host.clone(),
            instance_id: first_instance,
            last_seen_at: initial_time,
            last_sent_at: initial_time,
            flag: LeaseFlag::None,
        }]
    );

    let later_time = build_timestamp(T_HEARTBEAT_LATER_SECONDS);
    store
        .record_heartbeat(
            &host,
            &build_heartbeat(second_instance, HASH_STORED, later_time),
            later_time,
        )
        .unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].instance_id, second_instance);
    assert_eq!(leases[0].last_seen_at, later_time);
    assert_eq!(leases[0].flag, LeaseFlag::None);

    let conflict_time = build_timestamp(T_CONFLICT_SECONDS);
    store
        .record_heartbeat(
            &host,
            &build_heartbeat(first_instance, HASH_STORED, conflict_time),
            conflict_time,
        )
        .unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(
        leases[0].instance_id, second_instance,
        "current owner unchanged"
    );
    assert_eq!(leases[0].flag, LeaseFlag::Conflict);

    store.resolve_conflict(&host, second_instance).unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].instance_id, second_instance);
    assert_eq!(leases[0].flag, LeaseFlag::None);

    let unknown = Uuid::new_v4();
    let error = store.resolve_conflict(&host, unknown).unwrap_err();
    assert!(matches!(error, StoreError::UnknownInstance { .. }));
}

#[test]
fn superseded_heartbeat_after_ttl_is_ignored() {
    let store = Store::open_in_memory().unwrap();
    let host = build_reporter_id(HOST_A);
    let first_instance = Uuid::new_v4();
    let second_instance = Uuid::new_v4();
    let initial_time = build_timestamp(T0_SECONDS);

    store
        .record_heartbeat(
            &host,
            &build_heartbeat(first_instance, HASH_STORED, initial_time),
            initial_time,
        )
        .unwrap();
    store
        .record_heartbeat(
            &host,
            &build_heartbeat(second_instance, HASH_STORED, initial_time),
            initial_time,
        )
        .unwrap();
    let late = build_timestamp(T_AFTER_TTL_SECONDS);
    store
        .record_heartbeat(
            &host,
            &build_heartbeat(first_instance, HASH_STORED, late),
            late,
        )
        .unwrap();

    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].instance_id, second_instance);
    assert_eq!(leases[0].flag, LeaseFlag::None);
}

#[test]
fn superseded_heartbeat_conflict_uses_configured_ttl() {
    let config = Config {
        heartbeat_ttl_seconds: CONFIGURED_HEARTBEAT_TTL_SECONDS,
        ..Config::default()
    };
    let store = Store::open_in_memory_with_config(config).unwrap();
    let host = build_reporter_id(HOST_A);
    let first_instance = Uuid::new_v4();
    let second_instance = Uuid::new_v4();
    let initial_time = build_timestamp(T0_SECONDS);

    store
        .record_heartbeat(
            &host,
            &build_heartbeat(first_instance, HASH_STORED, initial_time),
            initial_time,
        )
        .unwrap();
    store
        .record_heartbeat(
            &host,
            &build_heartbeat(second_instance, HASH_STORED, initial_time),
            initial_time,
        )
        .unwrap();
    let at_ttl = build_timestamp(T0_SECONDS + i64::from(CONFIGURED_HEARTBEAT_TTL_SECONDS));
    store
        .record_heartbeat(
            &host,
            &build_heartbeat(first_instance, HASH_STORED, at_ttl),
            at_ttl,
        )
        .unwrap();

    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].instance_id, second_instance);
    assert_eq!(leases[0].flag, LeaseFlag::Conflict);
}

#[test]
fn leaving_only_applies_to_the_current_instance() {
    let store = Store::open_in_memory().unwrap();
    let host = build_reporter_id(HOST_A);
    let first_instance = Uuid::new_v4();
    let second_instance = Uuid::new_v4();
    let initial_time = build_timestamp(T0_SECONDS);

    store
        .record_heartbeat(
            &host,
            &build_heartbeat(first_instance, HASH_STORED, initial_time),
            initial_time,
        )
        .unwrap();
    store
        .record_heartbeat(
            &host,
            &build_heartbeat(second_instance, HASH_STORED, initial_time),
            initial_time,
        )
        .unwrap();

    store
        .record_leaving(
            &host,
            first_instance,
            build_timestamp(T_STALE_LEAVING_SECONDS),
        )
        .unwrap();
    assert_eq!(
        store.load().unwrap().leases.unwrap()[0].flag,
        LeaseFlag::None,
        "stale instance must not stop the lease"
    );

    store
        .record_leaving(
            &host,
            second_instance,
            build_timestamp(T_CURRENT_LEAVING_SECONDS),
        )
        .unwrap();
    assert_eq!(
        store.load().unwrap().leases.unwrap()[0].flag,
        LeaseFlag::Leaving
    );

    let later_time = build_timestamp(T_HEARTBEAT_LATER_SECONDS);
    store
        .record_heartbeat(
            &host,
            &build_heartbeat(second_instance, HASH_STORED, later_time),
            later_time,
        )
        .unwrap();
    let leases = store.load().unwrap().leases.unwrap();
    assert_eq!(leases[0].flag, LeaseFlag::None);
    assert_eq!(leases[0].last_seen_at, later_time);
}

#[test]
fn identity_links_round_trip_and_unlink() {
    let store = Store::open_in_memory().unwrap();
    let subject = build_reporter_id(VM_A1);
    let host = build_reporter_id(HOST_A);
    let now = build_timestamp(T0_SECONDS);

    store.link(&subject, &host, VM_A1, now).unwrap();
    assert_eq!(
        store.load().unwrap().links,
        vec![IdentityLink {
            subject_reporter: subject.clone(),
            host_reporter: host.clone(),
            child_key: VM_A1.to_owned(),
            decided_at: now,
        }]
    );

    let later = build_timestamp(T_LATER_SECONDS);
    store.link(&subject, &host, VM_A2, later).unwrap();
    let links = store.load().unwrap().links;
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].child_key, VM_A2);
    assert_eq!(links[0].decided_at, later);

    store.unlink(&subject).unwrap();
    assert!(store.load().unwrap().links.is_empty());
    store.unlink(&subject).unwrap();
}

#[test]
fn migrates_identity_links_from_version_2_to_latest_schema() {
    let (_directory, database) = create_temp_database();
    let connection = rusqlite::Connection::open(&database).unwrap();
    connection.execute_batch(MIGRATIONS_SQL).unwrap();
    connection.execute_batch(TOKENS_MIGRATION_SQL).unwrap();
    connection
        .pragma_update(None, PRAGMA_USER_VERSION, TOKENS_SCHEMA_VERSION)
        .unwrap();
    let decided_at = build_timestamp(T0_SECONDS);
    let decided_at_text = serde_json::to_value(decided_at)
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned();
    connection
        .execute(
            INSERT_LEGACY_IDENTITY_LINK_SQL,
            [VM_A1, HOST_A, VM_A1, decided_at_text.as_str()],
        )
        .unwrap();
    drop(connection);

    let store = Store::open(&database).unwrap();
    assert_eq!(
        store.load().unwrap().links,
        vec![IdentityLink {
            subject_reporter: build_reporter_id(VM_A1),
            host_reporter: build_reporter_id(HOST_A),
            child_key: VM_A1.to_owned(),
            decided_at,
        }]
    );

    let connection = rusqlite::Connection::open(&database).unwrap();
    let version: i32 = connection
        .query_row(PRAGMA_USER_VERSION_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    let row: (String, String, String, String) = connection
        .query_row(SELECT_MIGRATED_IDENTITY_LINK_SQL, [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap();
    assert_eq!(
        row,
        (
            VM_A1.to_owned(),
            HOST_A.to_owned(),
            VM_A1.to_owned(),
            decided_at_text,
        )
    );
}

#[test]
fn meta_table_round_trips() {
    let (_directory, database) = create_temp_database();
    let store = Store::open(&database).unwrap();
    let connection = rusqlite::Connection::open(&database).unwrap();
    connection
        .execute(INSERT_META_VALUE_SQL, [META_KEY, META_VALUE])
        .unwrap();
    let value: String = connection
        .query_row(SELECT_META_VALUE_SQL, [META_KEY], |row| row.get(0))
        .unwrap();
    assert_eq!(value, META_VALUE);
    drop(connection);
    drop(store);
}

#[test]
fn load_reports_unreadable_leases_as_none() {
    let (_directory, database) = create_temp_database();
    let store = Store::open(&database).unwrap();
    let host = build_reporter_id(HOST_A);
    let now = build_timestamp(T0_SECONDS);
    store
        .put_report(&host, &build_report(Uuid::new_v4(), HOST_A), now)
        .unwrap();

    let connection = rusqlite::Connection::open(&database).unwrap();
    connection
        .execute(INSERT_UNREADABLE_LEASE_SQL, [HOST_A])
        .unwrap();
    drop(connection);

    let inputs = store.load().unwrap();
    assert!(inputs.leases.is_none());
    assert_eq!(inputs.reports.len(), 1);
}

#[test]
fn backup_opens_as_a_valid_database() {
    let (_source_directory, database) = create_temp_database();
    let (_target_directory, target) = create_temp_database();
    let store = Store::open(&database).unwrap();
    let host = build_reporter_id(HOST_A);
    let instance = Uuid::new_v4();
    let now = build_timestamp(T0_SECONDS);
    store
        .put_report(&host, &build_report(instance, HOST_A), now)
        .unwrap();
    store
        .record_heartbeat(&host, &build_heartbeat(instance, HASH_STORED, now), now)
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
    let connection = rusqlite::Connection::open(&target).unwrap();
    let integrity: String = connection
        .query_row(PRAGMA_INTEGRITY_CHECK_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, INTEGRITY_OK);
    let reports: i64 = connection
        .query_row(COUNT_REPORTS_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(reports, 1);
    drop(connection);

    let error = store.backup(&target).unwrap_err();
    assert!(matches!(error, StoreError::BackupExists(_)));
}

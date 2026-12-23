//! The backup command writes a database that opens cleanly.

mod common;

use std::path::{Path, PathBuf};

use common::constant::{
    BACKUP_FILE_NAME, DATABASE_SIDECAR_CONTENT, FIXED_NOW_SECONDS, REPORT_JSON, TEST_MACHINE_ID,
};
use common::{build_test_config, build_test_timestamp, create_test_token, seed_test_report};
use otti_api::TokenScope;
use otti_core::constant::SQLITE_FILE_SUFFIXES;
use otti_core::store::{Store, StoreError};
use otti_server::cli::CommandLineError;
use otti_server::config::ServerConfig;
use otti_server::constant::DATABASE_FILE_NAME;
use otti_server::server::backup_database;
use otti_test_support::constant::STATE_DIRECTORY_NAME;

/// Creates an empty state directory with a migrated database for backup tests.
fn prepare_state_directory(directory: &tempfile::TempDir) -> ServerConfig {
    let state_directory = directory.path().join(STATE_DIRECTORY_NAME);
    std::fs::create_dir_all(&state_directory).expect("create state directory");
    let database_path = state_directory.join(DATABASE_FILE_NAME);
    let store = Store::open(&database_path).expect("open store");
    drop(store);
    build_test_config(state_directory)
}

/// Builds the path of the database file or one of its SQLite sidecars.
fn build_database_file_path(database_path: &Path, suffix: &str) -> PathBuf {
    let mut path = database_path.as_os_str().to_os_string();
    path.push(suffix);
    PathBuf::from(path)
}

/// Writes synthetic SQLite sidecar files next to the database.
fn write_database_sidecars(database_path: &Path) {
    for suffix in SQLITE_FILE_SUFFIXES {
        if suffix.is_empty() {
            continue;
        }
        std::fs::write(
            build_database_file_path(database_path, suffix),
            DATABASE_SIDECAR_CONTENT,
        )
        .expect("write database sidecar");
    }
}

/// Removes the database file and every SQLite sidecar next to it.
fn remove_database_files(database_path: &Path) {
    for suffix in SQLITE_FILE_SUFFIXES {
        match std::fs::remove_file(build_database_file_path(database_path, suffix)) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("remove database file: {error}"),
        }
    }
}

#[test]
fn backup_writes_a_valid_database() {
    let directory = tempfile::tempdir().expect("temp dir");
    let config = prepare_state_directory(&directory);
    let backup_path = directory.path().join(BACKUP_FILE_NAME);
    backup_database(&config, &backup_path).expect("write backup");
    let backup = Store::open(&backup_path).expect("open backup as database");
    let inputs = backup.load().expect("load backup");
    assert!(inputs.reports.is_empty());
    assert!(inputs.links.is_empty());
}

#[test]
fn backup_restore_preserves_data_and_tokens() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_directory = directory.path().join(STATE_DIRECTORY_NAME);
    std::fs::create_dir_all(&state_directory).expect("create state directory");
    let database_path = state_directory.join(DATABASE_FILE_NAME);
    let config = build_test_config(state_directory.clone());
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let store = Store::open(&database_path).expect("open store");
    seed_test_report(&store, TEST_MACHINE_ID, REPORT_JSON, now);
    let admin_token = create_test_token(&store, TokenScope::Admin, None, now);
    let read_token = create_test_token(&store, TokenScope::Read, None, now);
    drop(store);

    let backup_path = directory.path().join(BACKUP_FILE_NAME);
    backup_database(&config, &backup_path).expect("write backup");
    write_database_sidecars(&database_path);
    for suffix in SQLITE_FILE_SUFFIXES {
        assert!(
            build_database_file_path(&database_path, suffix).exists(),
            "database file {suffix} exists before restore"
        );
    }
    remove_database_files(&database_path);
    for suffix in SQLITE_FILE_SUFFIXES {
        assert!(
            !build_database_file_path(&database_path, suffix).exists(),
            "database file {suffix} was removed before restore"
        );
    }
    std::fs::copy(&backup_path, &database_path).expect("restore backup");

    let restored = Store::open(&database_path).expect("open restored database");
    let inputs = restored.load().expect("load restored database");
    assert_eq!(inputs.reports.len(), 1);
    assert_eq!(restored.list_tokens().expect("list tokens").len(), 2);
    let admin = restored
        .authenticate_token(&admin_token, now)
        .expect("admin token authenticates");
    assert_eq!(admin.scope, TokenScope::Admin);
    let read = restored
        .authenticate_token(&read_token, now)
        .expect("read token authenticates");
    assert_eq!(read.scope, TokenScope::Read);
}

#[test]
fn backup_refuses_existing_target() {
    let directory = tempfile::tempdir().expect("temp dir");
    let config = prepare_state_directory(&directory);
    let backup_path = directory.path().join(BACKUP_FILE_NAME);
    backup_database(&config, &backup_path).expect("write first backup");
    let error = backup_database(&config, &backup_path).expect_err("existing target is rejected");
    assert!(matches!(
        error,
        CommandLineError::Store(StoreError::BackupExists(_))
    ));
}

#[test]
fn backup_reports_missing_database() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_directory = directory.path().join(STATE_DIRECTORY_NAME);
    std::fs::create_dir_all(&state_directory).expect("create state directory");
    let config = build_test_config(state_directory.clone());
    let backup_path = directory.path().join(BACKUP_FILE_NAME);
    let error = backup_database(&config, &backup_path).expect_err("missing database");
    assert!(matches!(
        error,
        CommandLineError::DatabaseMissing(path)
            if path == state_directory.join(DATABASE_FILE_NAME)
    ));
}

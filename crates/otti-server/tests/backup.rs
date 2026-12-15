//! The backup command writes a database that opens cleanly.

mod common;

use common::build_test_config;
use common::constant::{BACKUP_FILE_NAME, TEST_STATE_DIRECTORY_NAME};
use otti_core::store::{Store, StoreError};
use otti_server::cli::CommandLineError;
use otti_server::config::ServerConfig;
use otti_server::constant::DATABASE_FILE_NAME;
use otti_server::server::backup_database;

/// Creates an empty state directory with a migrated database for backup tests.
fn prepare_state_directory(directory: &tempfile::TempDir) -> ServerConfig {
    let state_directory = directory.path().join(TEST_STATE_DIRECTORY_NAME);
    std::fs::create_dir_all(&state_directory).expect("create state directory");
    let database_path = state_directory.join(DATABASE_FILE_NAME);
    let store = Store::open(&database_path).expect("open store");
    drop(store);
    build_test_config(state_directory)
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
    let state_directory = directory.path().join(TEST_STATE_DIRECTORY_NAME);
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

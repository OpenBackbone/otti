//! The backup command writes a database that opens cleanly.

mod common;

use common::build_test_config;
use common::constant::{BACKUP_FILE_NAME, TEST_STATE_DIRECTORY_NAME};
use otti_core::store::Store;
use otti_server::constant::DATABASE_FILE_NAME;
use otti_server::server::backup_database;

#[test]
fn backup_writes_a_valid_database() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_directory = directory.path().join(TEST_STATE_DIRECTORY_NAME);
    std::fs::create_dir_all(&state_directory).expect("create state directory");
    let database_path = state_directory.join(DATABASE_FILE_NAME);
    let store = Store::open(&database_path).expect("open store");
    drop(store);
    let config = build_test_config(state_directory);
    let backup_path = directory.path().join(BACKUP_FILE_NAME);
    backup_database(&config, &backup_path).expect("write backup");
    let backup = Store::open(&backup_path).expect("open backup as database");
    let inputs = backup.load().expect("load backup");
    assert!(inputs.reports.is_empty());
    assert!(inputs.links.is_empty());
}

//! Bootstrap admin token file: permissions, stability and missing-file refusal.

#![cfg(unix)]

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use common::constant::*;
use common::{build_test_config, build_test_timestamp};
use otti_api::TokenScope;
use otti_core::store::Store;
use otti_server::bootstrap::{BootstrapError, ensure_admin_token, get_admin_token_path};
use otti_server::constant::{
    ADMIN_TOKEN_FILE_MODE, ADMIN_TOKEN_FILE_NAME, ADMIN_TOKEN_FILE_TRAILING_NEWLINE,
    DATABASE_FILE_NAME,
};

fn build_bootstrap_state() -> (tempfile::TempDir, PathBuf, Store, otti_server::ServerConfig) {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_directory = directory.path().join(TEST_STATE_DIRECTORY_NAME);
    std::fs::create_dir_all(&state_directory).expect("create state directory");
    let config = build_test_config(state_directory.clone());
    let database_path = state_directory.join(DATABASE_FILE_NAME);
    let store = Store::open(&database_path).expect("open store");
    (directory, database_path, store, config)
}

fn read_file_mode(path: &std::path::Path) -> u32 {
    std::fs::metadata(path)
        .expect("file metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS_MASK
}

#[test]
fn bootstrap_writes_private_token_once_across_restarts() {
    let (_directory, database_path, store, config) = build_bootstrap_state();
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    ensure_admin_token(&store, &config, now).expect("bootstrap admin token");

    let token_path = get_admin_token_path(&config);
    assert_eq!(token_path, config.state_dir.join(ADMIN_TOKEN_FILE_NAME));
    assert_eq!(read_file_mode(&token_path), ADMIN_TOKEN_FILE_MODE);
    let token_file = std::fs::read_to_string(&token_path).expect("read admin token");
    assert!(token_file.ends_with(ADMIN_TOKEN_FILE_TRAILING_NEWLINE));
    let token = token_file
        .trim_end_matches(ADMIN_TOKEN_FILE_TRAILING_NEWLINE)
        .to_owned();
    let authentication = store
        .authenticate_token(&token, now)
        .expect("admin token authenticates");
    assert_eq!(authentication.scope, TokenScope::Admin);
    drop(store);

    let reopened = Store::open(&database_path).expect("reopen store");
    ensure_admin_token(&reopened, &config, now).expect("second start keeps token");
    assert_eq!(
        std::fs::read_to_string(&token_path).expect("read token after restart"),
        token_file
    );
    assert_eq!(read_file_mode(&token_path), ADMIN_TOKEN_FILE_MODE);
    assert_eq!(reopened.list_tokens().expect("list tokens").len(), 1);
}

#[test]
fn bootstrap_refuses_wider_permissions() {
    let (_directory, _database_path, store, config) = build_bootstrap_state();
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    ensure_admin_token(&store, &config, now).expect("bootstrap admin token");
    let token_path = get_admin_token_path(&config);
    std::fs::set_permissions(
        &token_path,
        std::fs::Permissions::from_mode(TEST_WIDE_ADMIN_TOKEN_MODE),
    )
    .expect("widen permissions");

    let error = ensure_admin_token(&store, &config, now).expect_err("wider permissions refused");
    assert!(matches!(
        error,
        BootstrapError::PermissionsTooWide { path, mode }
            if path == token_path && mode == TEST_WIDE_ADMIN_TOKEN_MODE
    ));
}

#[test]
fn bootstrap_accepts_owner_only_permissions() {
    let (_directory, _database_path, store, config) = build_bootstrap_state();
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    ensure_admin_token(&store, &config, now).expect("bootstrap admin token");
    let token_path = get_admin_token_path(&config);
    std::fs::set_permissions(
        &token_path,
        std::fs::Permissions::from_mode(TEST_OWNER_ONLY_ADMIN_TOKEN_MODE),
    )
    .expect("set owner-only permissions");

    ensure_admin_token(&store, &config, now).expect("owner-only permissions accepted");
    assert_eq!(
        read_file_mode(&token_path),
        TEST_OWNER_ONLY_ADMIN_TOKEN_MODE
    );
    assert_eq!(store.list_tokens().expect("list tokens").len(), 1);
}

#[test]
fn bootstrap_does_not_regenerate_missing_token_file() {
    let (_directory, _database_path, store, config) = build_bootstrap_state();
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    ensure_admin_token(&store, &config, now).expect("bootstrap admin token");
    let token_path = get_admin_token_path(&config);
    std::fs::remove_file(&token_path).expect("remove admin token file");

    let error = ensure_admin_token(&store, &config, now).expect_err("missing file refused");
    assert!(matches!(
        error,
        BootstrapError::TokenMissing { path } if path == token_path
    ));
    assert!(!token_path.exists());
    assert_eq!(store.list_tokens().expect("list tokens").len(), 1);
}

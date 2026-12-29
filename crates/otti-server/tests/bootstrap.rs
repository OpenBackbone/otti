//! Bootstrap admin token file: permissions, stability and missing-file refusal.

#![cfg(unix)]

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use common::constant::*;
use common::{build_test_config, build_test_timestamp};
use otti_api::{Timestamp, TokenScope};
use otti_core::store::{AuthenticatedToken, NewToken, Store, StoreError, TokenRejection};
use otti_server::bootstrap::{BootstrapError, ensure_admin_token, get_admin_token_path};
use otti_server::constant::{
    ADMIN_TOKEN_FILE_NAME, ADMIN_TOKEN_FILE_TRAILING_NEWLINE, DATABASE_FILE_NAME,
};
use otti_shared::constant::PRIVATE_FILE_MODE;
use otti_test_support::constant::{
    OWNER_EXECUTE_FILE_MODE, PERMISSIVE_FILE_MODE, STATE_DIRECTORY_NAME, SYMLINK_TARGET_NAME,
};
use otti_test_support::{get_mode, write_file_with_mode};

fn build_bootstrap_state() -> (tempfile::TempDir, PathBuf, Store, otti_server::ServerConfig) {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_directory = directory.path().join(STATE_DIRECTORY_NAME);
    std::fs::create_dir_all(&state_directory).expect("create state directory");
    let config = build_test_config(state_directory.clone());
    let database_path = state_directory.join(DATABASE_FILE_NAME);
    let store = Store::open(&database_path).expect("open store");
    (directory, database_path, store, config)
}

fn bootstrap_state_with_token() -> (tempfile::TempDir, PathBuf, Store, otti_server::ServerConfig) {
    let state = build_bootstrap_state();
    ensure_admin_token(&state.2, &state.3, build_test_timestamp(FIXED_NOW_SECONDS))
        .expect("bootstrap admin token");
    state
}

fn read_bootstrap_token(token_path: &std::path::Path) -> (String, String) {
    let token_file = std::fs::read_to_string(token_path).expect("read admin token");
    let token = token_file
        .trim_end_matches(ADMIN_TOKEN_FILE_TRAILING_NEWLINE)
        .to_owned();
    (token_file, token)
}

fn authenticate_admin(store: &Store, token: &str, now: Timestamp) -> AuthenticatedToken {
    store
        .authenticate_token(token, now)
        .expect("admin token authenticates")
}

fn reopen_store(database_path: &std::path::Path) -> Store {
    Store::open(database_path).expect("reopen store")
}

fn assert_stale_admin_token(
    store: &Store,
    config: &otti_server::ServerConfig,
    now: Timestamp,
    message: &str,
) {
    let token_path = get_admin_token_path(config);
    let error = ensure_admin_token(store, config, now).expect_err(message);
    assert!(matches!(
        error,
        BootstrapError::StaleAdminToken { path } if path == token_path
    ));
}

#[test]
fn bootstrap_writes_private_token_once_across_restarts() {
    let (_directory, database_path, store, config) = bootstrap_state_with_token();
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let token_path = get_admin_token_path(&config);
    assert_eq!(token_path, config.state_dir.join(ADMIN_TOKEN_FILE_NAME));
    assert_eq!(get_mode(&token_path), PRIVATE_FILE_MODE);
    let (token_file, token) = read_bootstrap_token(&token_path);
    assert!(token_file.ends_with(ADMIN_TOKEN_FILE_TRAILING_NEWLINE));
    let authentication = authenticate_admin(&store, &token, now);
    assert_eq!(authentication.scope, TokenScope::Admin);
    drop(store);

    let reopened = reopen_store(&database_path);
    ensure_admin_token(&reopened, &config, now).expect("second start keeps token");
    assert_eq!(
        std::fs::read_to_string(&token_path).expect("read token after restart"),
        token_file
    );
    assert_eq!(get_mode(&token_path), PRIVATE_FILE_MODE);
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
        std::fs::Permissions::from_mode(PERMISSIVE_FILE_MODE),
    )
    .expect("widen permissions");

    let error = ensure_admin_token(&store, &config, now).expect_err("wider permissions refused");
    assert!(matches!(
        error,
        BootstrapError::PermissionsTooWide { path, mode }
            if path == token_path && mode == PERMISSIVE_FILE_MODE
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
        std::fs::Permissions::from_mode(OWNER_EXECUTE_FILE_MODE),
    )
    .expect("set owner-only permissions");

    ensure_admin_token(&store, &config, now).expect("owner-only permissions accepted");
    assert_eq!(get_mode(&token_path), OWNER_EXECUTE_FILE_MODE);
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

#[test]
fn bootstrap_rolls_back_when_token_file_cannot_be_written() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    let config = build_test_config(state_dir.clone());
    let store = Store::open_in_memory().expect("open store");
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let token_path = get_admin_token_path(&config);

    let error = ensure_admin_token(&store, &config, now).expect_err("token write fails");
    assert!(matches!(error, BootstrapError::Io { path, .. } if path == token_path));
    assert!(!token_path.exists());
    assert!(store.list_tokens().expect("list tokens").is_empty());

    std::fs::create_dir(&state_dir).expect("create state directory");
    ensure_admin_token(&store, &config, now).expect("retry succeeds after rollback");
    assert!(token_path.is_file());
    assert_eq!(store.list_tokens().expect("list tokens").len(), 1);
}

#[test]
fn bootstrap_rejects_stale_admin_token_file() {
    let (_directory, _database_path, store, config) = build_bootstrap_state();
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let admin = store
        .create_token(
            &NewToken {
                scope: TokenScope::Admin,
                reporter_id: None,
                expires_at: None,
            },
            now,
        )
        .expect("create unrecorded admin token");
    let token_path = get_admin_token_path(&config);
    let contents = format!("{}{}", admin.token, ADMIN_TOKEN_FILE_TRAILING_NEWLINE);
    write_file_with_mode(&token_path, &contents, PRIVATE_FILE_MODE);

    assert_stale_admin_token(&store, &config, now, "stale token refused");
    assert_eq!(store.list_tokens().expect("list tokens").len(), 1);
}

#[test]
fn bootstrap_rejects_wrong_secret_for_recorded_bootstrap_token() {
    let (_directory, _database_path, store, config) = bootstrap_state_with_token();
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let token_path = get_admin_token_path(&config);
    let (_token_file, mut wrong_token) = read_bootstrap_token(&token_path);
    let last = wrong_token.pop().expect("token secret");
    wrong_token.push(if last == '0' { '1' } else { '0' });
    let contents = format!("{wrong_token}{ADMIN_TOKEN_FILE_TRAILING_NEWLINE}");
    write_file_with_mode(&token_path, &contents, PRIVATE_FILE_MODE);

    assert_stale_admin_token(&store, &config, now, "wrong secret refused");
    assert_eq!(
        std::fs::read_to_string(&token_path).expect("read token after rejection"),
        contents
    );
}

#[test]
fn bootstrap_rejects_malformed_admin_token_file() {
    let (_directory, _database_path, store, config) = bootstrap_state_with_token();
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let token_path = get_admin_token_path(&config);
    write_file_with_mode(
        &token_path,
        MALFORMED_ADMIN_TOKEN_CONTENT,
        PRIVATE_FILE_MODE,
    );

    assert_stale_admin_token(&store, &config, now, "malformed token refused");
    assert_eq!(
        std::fs::read_to_string(&token_path).expect("read malformed token"),
        MALFORMED_ADMIN_TOKEN_CONTENT
    );
}

#[test]
fn bootstrap_accepts_revoked_recorded_admin_token_file() {
    let (_directory, database_path, store, config) = bootstrap_state_with_token();
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let token_path = get_admin_token_path(&config);
    let (token_file, token) = read_bootstrap_token(&token_path);
    let bootstrap = authenticate_admin(&store, &token, now);
    let replacement = NewToken {
        scope: TokenScope::Admin,
        reporter_id: None,
        expires_at: None,
    };
    store
        .create_token(&replacement, now)
        .expect("create replacement admin token");
    store
        .revoke_token(&bootstrap.id, now)
        .expect("revoke bootstrap admin token");
    assert!(matches!(
        store.authenticate_token(&token, now),
        Err(StoreError::TokenRejected(TokenRejection::Revoked))
    ));
    let reopened = {
        drop(store);
        reopen_store(&database_path)
    };
    ensure_admin_token(&reopened, &config, now)
        .expect("revoked bootstrap token file still matches the recorded token");
    assert_eq!(
        std::fs::read_to_string(&token_path).expect("read token after restart"),
        token_file
    );
}

#[test]
fn bootstrap_rejects_symlink_admin_token_file() {
    let (_directory, _database_path, store, config) = build_bootstrap_state();
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let target = config.state_dir.join(SYMLINK_TARGET_NAME);
    std::fs::write(&target, ADMIN_TOKEN_SYMLINK_TARGET_CONTENT).expect("write symlink target");
    let token_path = get_admin_token_path(&config);
    std::os::unix::fs::symlink(&target, &token_path).expect("create symlink");

    let error = ensure_admin_token(&store, &config, now).expect_err("symlink refused");
    assert!(matches!(
        error,
        BootstrapError::NotRegularFile { path } if path == token_path
    ));
    assert!(
        std::fs::symlink_metadata(&token_path)
            .expect("symlink metadata")
            .file_type()
            .is_symlink()
    );
}

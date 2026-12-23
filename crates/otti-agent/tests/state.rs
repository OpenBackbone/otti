//! Agent state directory and collect token storage.

mod common;

use common::constant::*;
use otti_agent::constant::{COLLECT_TOKEN_FILE_NAME, IDENTITY_FILE_NAME};
use otti_agent::state::{AgentState, StateError};
use otti_shared::constant::{PRIVATE_DIRECTORY_MODE, PRIVATE_FILE_MODE};
use otti_test_support::constant::{
    PERMISSIVE_FILE_MODE, STATE_DIRECTORY_NAME, TOKEN_FILE_INTERNAL_WHITESPACE,
};
use otti_test_support::{get_mode, write_file_with_mode};

#[test]
fn opening_state_creates_private_directory() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    let state = AgentState::open(&state_dir).expect("open state");
    assert_eq!(state.get_state_directory(), state_dir.as_path());
    assert_eq!(
        state.get_collect_token_path(),
        state_dir.join(COLLECT_TOKEN_FILE_NAME)
    );
    assert_eq!(
        state.get_identity_path(),
        state_dir.join(IDENTITY_FILE_NAME)
    );
    assert_eq!(get_mode(&state_dir), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn collect_token_round_trips_with_private_permissions() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    let state = AgentState::open(&state_dir).expect("open state");
    assert_eq!(
        state.load_collect_token().expect("load initial token"),
        None
    );
    state
        .store_collect_token(TEST_COLLECT_TOKEN)
        .expect("store collect token");
    assert_eq!(
        state.load_collect_token().expect("load stored token"),
        Some(TEST_COLLECT_TOKEN.to_owned())
    );
    let token_path = state.get_collect_token_path();
    assert_eq!(get_mode(&token_path), PRIVATE_FILE_MODE);
    let entries: Vec<_> = std::fs::read_dir(&state_dir)
        .expect("state directory")
        .map(|entry| entry.expect("state entry").file_name())
        .collect();
    assert_eq!(
        entries,
        vec![std::ffi::OsString::from(COLLECT_TOKEN_FILE_NAME)]
    );
}

#[test]
fn collect_token_with_permissive_file_is_invalid() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    let state = AgentState::open(&state_dir).expect("open state");
    let token_path = state.get_collect_token_path();
    write_file_with_mode(&token_path, TEST_COLLECT_TOKEN, PERMISSIVE_FILE_MODE);
    let error = state
        .load_collect_token()
        .expect_err("permissive collect token file");
    assert!(matches!(
        error,
        StateError::InvalidCollectToken { path } if path == token_path
    ));
}

#[test]
fn collect_token_with_whitespace_is_invalid() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    let state = AgentState::open(&state_dir).expect("open state");
    let token_path = state.get_collect_token_path();
    let contents = [
        TEST_COLLECT_TOKEN,
        TOKEN_FILE_INTERNAL_WHITESPACE,
        TEST_COLLECT_TOKEN,
    ]
    .concat();
    write_file_with_mode(&token_path, &contents, PRIVATE_FILE_MODE);
    let error = state
        .load_collect_token()
        .expect_err("collect token with whitespace");
    assert!(matches!(
        error,
        StateError::InvalidCollectToken { path } if path == token_path
    ));
}

#[test]
fn collect_token_with_invalid_utf8_is_invalid() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    let state = AgentState::open(&state_dir).expect("open state");
    let token_path = state.get_collect_token_path();
    write_file_with_mode(&token_path, INVALID_UTF8_COLLECT_TOKEN, PRIVATE_FILE_MODE);
    let error = state
        .load_collect_token()
        .expect_err("invalid UTF-8 collect token");
    assert!(matches!(
        error,
        StateError::InvalidCollectToken { path } if path == token_path
    ));
}

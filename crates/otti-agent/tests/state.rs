//! Agent state directory and collect token storage.

mod common;

use std::os::unix::fs::PermissionsExt;

use common::constant::*;
use otti_agent::constant::{COLLECT_TOKEN_FILE_NAME, IDENTITY_FILE_NAME};
use otti_agent::state::AgentState;
use otti_api::constant::{PERMISSION_BITS_MASK, PRIVATE_DIRECTORY_MODE, PRIVATE_FILE_MODE};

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
    let mode = std::fs::metadata(&state_dir)
        .expect("state directory metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS_MASK;
    assert_eq!(mode, PRIVATE_DIRECTORY_MODE);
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
    let mode = std::fs::metadata(&token_path)
        .expect("token metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS_MASK;
    assert_eq!(mode, PRIVATE_FILE_MODE);
    let entries: Vec<_> = std::fs::read_dir(&state_dir)
        .expect("state directory")
        .map(|entry| entry.expect("state entry").file_name())
        .collect();
    assert_eq!(
        entries,
        vec![std::ffi::OsString::from(COLLECT_TOKEN_FILE_NAME)]
    );
}

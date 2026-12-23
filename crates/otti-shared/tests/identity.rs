//! Shared weak identity parsing and persistence helpers.

mod common;

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use common::constant::*;
use otti_api::constant::{NODE_IDENTITY_HEX_LENGTH, UNINITIALIZED_MACHINE_ID};
use otti_shared::constant::{
    IDENTITY_FILE_NAME, IDENTITY_PATH_MISSING_PARENT_MESSAGE, PRIVATE_DIRECTORY_MODE,
    PRIVATE_FILE_MODE,
};
use otti_shared::identity::{
    IdentityError, is_lowercase_hex, is_valid_persisted_identity, load_or_create_weak_identity,
    parse_machine_id,
};
use otti_shared::private_file::PrivateDirectoryPolicy;
use otti_test_support::constant::{
    EXISTING_DIRECTORY_MODE, FORBIDDEN_PRIVATE_FILE_MODES, MACHINE_ID_EMPTY_FIXTURE,
    MACHINE_ID_UNINITIALIZED_FIXTURE, MACHINE_ID_VALID_FIXTURE, STATE_DIRECTORY_NAME,
    SYMLINK_TARGET_NAME, TEST_MACHINE_ID,
};
use otti_test_support::{get_mode, write_file_with_mode};

fn assert_invalid_persisted_identity(result: Result<String, IdentityError>, identity_path: &Path) {
    let error = result.expect_err("invalid identity file rejected");
    assert!(matches!(
        error,
        IdentityError::InvalidPersistedIdentity { path } if path == identity_path
    ));
}

#[test]
fn parse_machine_id_trims_valid_value() {
    assert_eq!(
        parse_machine_id(MACHINE_ID_VALID_FIXTURE),
        Some(TEST_MACHINE_ID)
    );
}

#[test]
fn parse_machine_id_rejects_empty_whitespace_and_uninitialized_values() {
    assert_eq!(parse_machine_id(MACHINE_ID_EMPTY_FIXTURE), None);
    assert_eq!(parse_machine_id(""), None);
    assert_eq!(parse_machine_id(MACHINE_ID_UNINITIALIZED_FIXTURE), None);
    let uninitialized =
        std::str::from_utf8(UNINITIALIZED_MACHINE_ID).expect("placeholder is UTF-8");
    assert_eq!(parse_machine_id(uninitialized), None);
}

#[test]
fn is_lowercase_hex_requires_exact_length_and_lowercase_hex_digits() {
    assert!(is_lowercase_hex(TEST_MACHINE_ID, NODE_IDENTITY_HEX_LENGTH));
    assert!(!is_lowercase_hex(
        SHORT_MACHINE_ID,
        NODE_IDENTITY_HEX_LENGTH
    ));
    assert!(!is_lowercase_hex(TEST_MACHINE_ID, SHORT_MACHINE_ID.len()));
    assert!(!is_lowercase_hex(
        UPPERCASE_MACHINE_ID,
        NODE_IDENTITY_HEX_LENGTH
    ));
    assert!(!is_lowercase_hex(
        NON_HEX_MACHINE_ID,
        NODE_IDENTITY_HEX_LENGTH
    ));
}

#[test]
fn is_valid_persisted_identity_accepts_only_32_lowercase_hex_digits() {
    assert!(is_valid_persisted_identity(TEST_MACHINE_ID));
    assert!(!is_valid_persisted_identity(SHORT_MACHINE_ID));
    assert!(!is_valid_persisted_identity(UPPERCASE_MACHINE_ID));
    assert!(!is_valid_persisted_identity(NON_HEX_MACHINE_ID));
}

#[test]
fn load_or_create_weak_identity_creates_private_persisted_identity() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    let identity_path = state_dir.join(IDENTITY_FILE_NAME);
    let first = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::Enforce)
        .expect("create weak identity");
    assert_eq!(first.len(), NODE_IDENTITY_HEX_LENGTH);
    assert!(is_lowercase_hex(&first, NODE_IDENTITY_HEX_LENGTH));
    assert_eq!(get_mode(&state_dir), PRIVATE_DIRECTORY_MODE);
    assert_eq!(get_mode(&identity_path), PRIVATE_FILE_MODE);
    assert_eq!(
        fs::read_to_string(&identity_path).expect("read identity file"),
        first
    );

    let second = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::Enforce)
        .expect("reload weak identity");
    assert_eq!(second, first);
}

#[test]
fn load_or_create_weak_identity_returns_existing_valid_identity() {
    let directory = tempfile::tempdir().expect("temp dir");
    let identity_path = directory.path().join(IDENTITY_FILE_NAME);
    write_file_with_mode(&identity_path, MACHINE_ID_VALID_FIXTURE, PRIVATE_FILE_MODE);
    let identity = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::Enforce)
        .expect("load existing identity");
    assert_eq!(identity, TEST_MACHINE_ID);
    assert_eq!(
        fs::read_to_string(&identity_path).expect("read identity file"),
        MACHINE_ID_VALID_FIXTURE
    );
}

#[test]
fn load_or_create_weak_identity_rejects_invalid_persisted_contents() {
    let directory = tempfile::tempdir().expect("temp dir");
    let identity_path = directory.path().join(IDENTITY_FILE_NAME);
    for contents in [
        MACHINE_ID_EMPTY_FIXTURE,
        SHORT_MACHINE_ID,
        UPPERCASE_MACHINE_ID,
        NON_HEX_MACHINE_ID,
    ] {
        write_file_with_mode(&identity_path, contents, PRIVATE_FILE_MODE);
        let result = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::Enforce);
        assert_invalid_persisted_identity(result, &identity_path);
    }
}

#[test]
fn load_or_create_weak_identity_rejects_permissive_file() {
    let directory = tempfile::tempdir().expect("temp dir");
    let identity_path = directory.path().join(IDENTITY_FILE_NAME);
    for mode in FORBIDDEN_PRIVATE_FILE_MODES {
        write_file_with_mode(&identity_path, TEST_MACHINE_ID, mode);
        let result = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::Enforce);
        assert_invalid_persisted_identity(result, &identity_path);
    }
}

#[test]
fn load_or_create_weak_identity_rejects_symlink() {
    let directory = tempfile::tempdir().expect("temp dir");
    let target_path = directory.path().join(SYMLINK_TARGET_NAME);
    write_file_with_mode(&target_path, TEST_MACHINE_ID, PRIVATE_FILE_MODE);
    let identity_path = directory.path().join(IDENTITY_FILE_NAME);
    std::os::unix::fs::symlink(&target_path, &identity_path).expect("create identity symlink");
    let result = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::Enforce);
    assert_invalid_persisted_identity(result, &identity_path);
}

#[test]
fn load_or_create_weak_identity_rejects_non_regular_file() {
    let directory = tempfile::tempdir().expect("temp dir");
    let identity_path = directory.path().join(IDENTITY_FILE_NAME);
    fs::create_dir(&identity_path).expect("create directory at identity path");
    let result = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::Enforce);
    assert_invalid_persisted_identity(result, &identity_path);
}

#[test]
fn load_or_create_weak_identity_rejects_non_utf8_file() {
    let directory = tempfile::tempdir().expect("temp dir");
    let identity_path = directory.path().join(IDENTITY_FILE_NAME);
    write_file_with_mode(&identity_path, INVALID_UTF8_IDENTITY, PRIVATE_FILE_MODE);
    let result = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::Enforce);
    assert_invalid_persisted_identity(result, &identity_path);
}

#[test]
fn load_or_create_weak_identity_creates_missing_parents_with_enforce() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(NESTED_STATE_DIRECTORY_PATH);
    let identity_path = state_dir.join(IDENTITY_FILE_NAME);
    let identity = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::Enforce)
        .expect("create identity with nested parents");
    assert!(is_valid_persisted_identity(&identity));
    assert_eq!(get_mode(&state_dir), PRIVATE_DIRECTORY_MODE);
    let parent = state_dir.parent().expect("state directory parent");
    assert_eq!(get_mode(parent), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn load_or_create_weak_identity_enforce_no_link_creates_private_directory() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    let identity_path = state_dir.join(IDENTITY_FILE_NAME);
    let identity =
        load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::EnforceNoLink)
            .expect("create identity with private directory");
    assert!(is_valid_persisted_identity(&identity));
    assert_eq!(get_mode(&state_dir), PRIVATE_DIRECTORY_MODE);
    assert_eq!(get_mode(&identity_path), PRIVATE_FILE_MODE);
}

#[test]
fn load_or_create_weak_identity_enforce_no_link_requires_existing_parent() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(MISSING_PARENT_STATE_DIRECTORY_PATH);
    let identity_path = state_dir.join(IDENTITY_FILE_NAME);
    let error = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::EnforceNoLink)
        .expect_err("missing parent directory");
    assert!(matches!(
        error,
        IdentityError::Io { path, source }
            if path == state_dir && source.kind() == io::ErrorKind::NotFound
    ));
    assert!(!identity_path.exists());
}

#[test]
fn load_or_create_weak_identity_create_only_preserves_existing_directory_mode() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(EXISTING_DIRECTORY_NAME);
    fs::create_dir(&state_dir).expect("create existing directory");
    fs::set_permissions(
        &state_dir,
        fs::Permissions::from_mode(EXISTING_DIRECTORY_MODE),
    )
    .expect("set existing directory mode");
    let identity_path = state_dir.join(IDENTITY_FILE_NAME);
    let identity = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::CreateOnly)
        .expect("create identity in existing directory");
    assert!(is_valid_persisted_identity(&identity));
    assert_eq!(get_mode(&state_dir), EXISTING_DIRECTORY_MODE);
}

#[test]
fn load_or_create_weak_identity_requires_identity_parent() {
    let identity_path = PathBuf::from(IDENTITY_PATH_WITHOUT_PARENT);
    let error = load_or_create_weak_identity(&identity_path, PrivateDirectoryPolicy::Enforce)
        .expect_err("identity path without parent");
    assert!(matches!(
        error,
        IdentityError::Io { path, source }
            if path == identity_path
                && source.kind() == io::ErrorKind::InvalidInput
                && source.to_string() == IDENTITY_PATH_MISSING_PARENT_MESSAGE
    ));
}

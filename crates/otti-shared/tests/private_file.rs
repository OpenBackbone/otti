//! Private file, directory and token-file helpers.

mod common;

use std::fmt::Display;
use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use common::constant::*;
use otti_shared::constant::{
    PRIVATE_DIRECTORY_MODE, PRIVATE_DIRECTORY_SYMLINK_MESSAGE, PRIVATE_FILE_INVALID_MESSAGE,
    PRIVATE_FILE_MODE, STATE_PATH_NOT_DIRECTORY_MESSAGE,
};
use otti_shared::private_file::{
    PrivateDirectoryPolicy, TokenFileError, ensure_private_directory, read_private_file,
    read_token_file, write_private_file,
};
use otti_test_support::constant::{
    EXISTING_DIRECTORY_MODE, STATE_DIRECTORY_NAME, SYMLINK_TARGET_NAME,
};
use otti_test_support::get_mode;

fn create_existing_directory(directory: &tempfile::TempDir) -> PathBuf {
    let state_dir = directory.path().join(EXISTING_DIRECTORY_NAME);
    fs::create_dir(&state_dir).expect("create existing directory");
    fs::set_permissions(
        &state_dir,
        fs::Permissions::from_mode(EXISTING_DIRECTORY_MODE),
    )
    .expect("set existing mode");
    state_dir
}

fn write_file_with_mode(path: &Path, contents: &str, mode: u32) {
    fs::write(path, contents).expect("write test file");
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("set test file mode");
}

fn assert_invalid_private_file<T: Display>(result: io::Result<T>) {
    let error = result.err().expect("invalid private file rejected");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(error.to_string(), PRIVATE_FILE_INVALID_MESSAGE);
}

#[test]
fn write_private_file_creates_private_file_without_temp_leftovers() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    write_private_file(&path, PRIVATE_FILE_TEST_CONTENTS).expect("write private file");
    assert_eq!(
        fs::read_to_string(&path).expect("read private file"),
        PRIVATE_FILE_TEST_CONTENTS
    );
    assert_eq!(get_mode(&path), PRIVATE_FILE_MODE);
    let entries: Vec<_> = fs::read_dir(directory.path())
        .expect("read directory")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    assert_eq!(
        entries,
        vec![std::ffi::OsString::from(PRIVATE_FILE_TEST_NAME)]
    );
}

#[test]
fn write_private_file_replaces_existing_contents() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    fs::write(&path, PRIVATE_FILE_TEST_CONTENTS).expect("write initial file");
    write_private_file(&path, PRIVATE_FILE_REPLACEMENT_CONTENTS).expect("replace private file");
    assert_eq!(
        fs::read_to_string(&path).expect("read replaced file"),
        PRIVATE_FILE_REPLACEMENT_CONTENTS
    );
    assert_eq!(get_mode(&path), PRIVATE_FILE_MODE);
}

#[test]
fn write_private_file_requires_file_name() {
    let error = write_private_file(Path::new(ROOT_DIRECTORY_PATH), PRIVATE_FILE_TEST_CONTENTS)
        .expect_err("path without file name");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn write_private_file_fails_without_parent_directory() {
    let directory = tempfile::tempdir().expect("temp dir");
    let missing_parent = directory.path().join(SYMLINK_TARGET_NAME);
    let path = missing_parent.join(PRIVATE_FILE_TEST_NAME);
    let error = write_private_file(&path, PRIVATE_FILE_TEST_CONTENTS)
        .expect_err("missing parent directory");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert!(!missing_parent.exists());
}

#[test]
fn create_only_creates_directory_with_private_mode() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(NESTED_STATE_DIRECTORY_PATH);
    ensure_private_directory(&state_dir, PrivateDirectoryPolicy::CreateOnly)
        .expect("create state directory");
    assert_eq!(get_mode(&state_dir), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn create_only_preserves_existing_directory_mode() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = create_existing_directory(&directory);
    ensure_private_directory(&state_dir, PrivateDirectoryPolicy::CreateOnly)
        .expect("keep existing directory");
    assert_eq!(get_mode(&state_dir), EXISTING_DIRECTORY_MODE);
}

#[test]
fn enforce_creates_missing_parents_with_private_mode() {
    let directory = tempfile::tempdir().expect("temp dir");
    let parent = directory.path().join(PARENT_DIRECTORY_NAME);
    let state_dir = parent.join(STATE_DIRECTORY_NAME);
    ensure_private_directory(&state_dir, PrivateDirectoryPolicy::Enforce)
        .expect("create state directory");
    assert_eq!(get_mode(&parent), PRIVATE_DIRECTORY_MODE);
    assert_eq!(get_mode(&state_dir), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn enforce_tightens_existing_directory_mode() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = create_existing_directory(&directory);
    ensure_private_directory(&state_dir, PrivateDirectoryPolicy::Enforce)
        .expect("enforce private directory");
    assert_eq!(get_mode(&state_dir), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn enforce_rejects_non_directory_path() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    fs::write(&path, PRIVATE_FILE_TEST_CONTENTS).expect("write file");
    let error = ensure_private_directory(&path, PrivateDirectoryPolicy::Enforce)
        .expect_err("file is not a directory");
    assert_eq!(error.kind(), std::io::ErrorKind::NotADirectory);
    assert_eq!(error.to_string(), STATE_PATH_NOT_DIRECTORY_MESSAGE);
}

#[test]
fn enforce_no_link_creates_single_private_directory() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    ensure_private_directory(&state_dir, PrivateDirectoryPolicy::EnforceNoLink)
        .expect("create directory");
    assert_eq!(get_mode(&state_dir), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn enforce_no_link_requires_existing_parent() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join(MISSING_PARENT_STATE_DIRECTORY_PATH);
    let error = ensure_private_directory(&state_dir, PrivateDirectoryPolicy::EnforceNoLink)
        .expect_err("missing parent directory");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn enforce_no_link_rejects_symlink_directory() {
    let directory = tempfile::tempdir().expect("temp dir");
    let target = directory.path().join(SYMLINK_TARGET_NAME);
    fs::create_dir(&target).expect("create symlink target");
    let link = directory.path().join(STATE_DIRECTORY_NAME);
    std::os::unix::fs::symlink(&target, &link).expect("create directory symlink");
    let error = ensure_private_directory(&link, PrivateDirectoryPolicy::EnforceNoLink)
        .expect_err("symlink directory");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert_eq!(error.to_string(), PRIVATE_DIRECTORY_SYMLINK_MESSAGE);
    assert_eq!(
        fs::metadata(&target).expect("target metadata").ino(),
        fs::symlink_metadata(&target)
            .expect("target link metadata")
            .ino()
    );
}

#[test]
fn read_private_file_reads_private_regular_file() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    write_file_with_mode(&path, PRIVATE_FILE_TEST_CONTENTS, PRIVATE_FILE_MODE);
    assert_eq!(
        read_private_file(&path).expect("read private file"),
        PRIVATE_FILE_TEST_CONTENTS
    );
}

#[test]
fn read_private_file_allows_owner_execute() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    write_file_with_mode(&path, PRIVATE_FILE_TEST_CONTENTS, OWNER_EXECUTE_FILE_MODE);
    assert_eq!(
        read_private_file(&path).expect("read owner execute file"),
        PRIVATE_FILE_TEST_CONTENTS
    );
}

#[test]
fn read_private_file_rejects_group_or_other_permission_bits() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    for mode in FORBIDDEN_PRIVATE_FILE_MODES {
        write_file_with_mode(&path, PRIVATE_FILE_TEST_CONTENTS, mode);
        assert_invalid_private_file(read_private_file(&path));
    }
}

#[test]
fn read_private_file_rejects_symlink() {
    let directory = tempfile::tempdir().expect("temp dir");
    let target = directory.path().join(SYMLINK_TARGET_NAME);
    write_file_with_mode(&target, PRIVATE_FILE_TEST_CONTENTS, PRIVATE_FILE_MODE);
    let link = directory.path().join(PRIVATE_FILE_TEST_NAME);
    std::os::unix::fs::symlink(&target, &link).expect("create file symlink");
    assert_invalid_private_file(read_private_file(&link));
}

#[test]
fn read_private_file_rejects_non_regular_file() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    fs::create_dir(&path).expect("create directory at file path");
    assert_invalid_private_file(read_private_file(&path));
}

#[test]
fn read_private_file_reports_missing_file() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    let error = read_private_file(&path).expect_err("missing private file");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn read_token_file_reads_and_trims_token() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    let contents = [
        TOKEN_FILE_SURROUNDING_WHITESPACE,
        TEST_BEARER_TOKEN,
        TOKEN_FILE_SURROUNDING_WHITESPACE,
    ]
    .concat();
    write_file_with_mode(&path, &contents, PRIVATE_FILE_MODE);
    assert_eq!(
        read_token_file(&path).expect("read token file"),
        TEST_BEARER_TOKEN
    );
}

#[test]
fn read_token_file_reports_missing_file() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    let error = read_token_file(&path).expect_err("missing token file");
    assert!(matches!(
        error,
        TokenFileError::Io { path: error_path, source }
            if error_path == path && source.kind() == io::ErrorKind::NotFound
    ));
}

#[test]
fn read_token_file_rejects_empty_contents() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    for contents in [EMPTY_TOKEN_FILE_CONTENTS, TOKEN_FILE_SURROUNDING_WHITESPACE] {
        write_file_with_mode(&path, contents, PRIVATE_FILE_MODE);
        let error = read_token_file(&path).expect_err("empty token file");
        assert!(matches!(
            error,
            TokenFileError::Empty { path: error_path } if error_path == path
        ));
    }
}

#[test]
fn read_token_file_rejects_internal_whitespace() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    let contents = [
        TEST_BEARER_TOKEN,
        TOKEN_FILE_INTERNAL_WHITESPACE,
        TEST_BEARER_TOKEN,
    ]
    .concat();
    write_file_with_mode(&path, &contents, PRIVATE_FILE_MODE);
    let error = read_token_file(&path).expect_err("token with whitespace");
    assert!(matches!(
        error,
        TokenFileError::ContainsWhitespace { path: error_path } if error_path == path
    ));
}

#[test]
fn read_token_file_rejects_permissive_file() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join(PRIVATE_FILE_TEST_NAME);
    write_file_with_mode(&path, TEST_BEARER_TOKEN, FORBIDDEN_PRIVATE_FILE_MODES[0]);
    let error = read_token_file(&path).expect_err("permissive token file");
    assert!(matches!(
        error,
        TokenFileError::Io { path: error_path, source }
            if error_path == path
                && source.kind() == io::ErrorKind::InvalidData
                && source.to_string() == PRIVATE_FILE_INVALID_MESSAGE
    ));
}

//! Private file and directory helpers.

mod common;

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;

use common::constant::*;
use otti_api::constant::{
    PRIVATE_DIRECTORY_MODE, PRIVATE_DIRECTORY_SYMLINK_MESSAGE, PRIVATE_FILE_MODE,
    STATE_PATH_NOT_DIRECTORY_MESSAGE,
};
use otti_api::{PrivateDirectoryPolicy, ensure_private_directory, write_private_file};

fn read_permission_bits(path: &Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode()
        & otti_api::constant::PERMISSION_BITS_MASK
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
    assert_eq!(read_permission_bits(&path), PRIVATE_FILE_MODE);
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
    assert_eq!(read_permission_bits(&path), PRIVATE_FILE_MODE);
}

#[test]
fn write_private_file_requires_file_name() {
    let error = write_private_file(Path::new("/"), PRIVATE_FILE_TEST_CONTENTS)
        .expect_err("path without file name");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn write_private_file_fails_without_parent_directory() {
    let directory = tempfile::tempdir().expect("temp dir");
    let missing_parent = directory.path().join(PRIVATE_DIRECTORY_SYMLINK_TARGET_NAME);
    let path = missing_parent.join(PRIVATE_FILE_TEST_NAME);
    let error = write_private_file(&path, PRIVATE_FILE_TEST_CONTENTS)
        .expect_err("missing parent directory");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert!(!missing_parent.exists());
}

#[test]
fn create_only_creates_directory_with_private_mode() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join("nested/state");
    ensure_private_directory(&state_dir, PrivateDirectoryPolicy::CreateOnly)
        .expect("create state directory");
    assert_eq!(read_permission_bits(&state_dir), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn create_only_preserves_existing_directory_mode() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join("existing");
    fs::create_dir(&state_dir).expect("create existing directory");
    fs::set_permissions(
        &state_dir,
        fs::Permissions::from_mode(EXISTING_DIRECTORY_MODE),
    )
    .expect("set existing mode");
    ensure_private_directory(&state_dir, PrivateDirectoryPolicy::CreateOnly)
        .expect("keep existing directory");
    assert_eq!(read_permission_bits(&state_dir), EXISTING_DIRECTORY_MODE);
}

#[test]
fn enforce_creates_missing_parents_with_private_mode() {
    let directory = tempfile::tempdir().expect("temp dir");
    let parent = directory.path().join("parent");
    let state_dir = parent.join("state");
    ensure_private_directory(&state_dir, PrivateDirectoryPolicy::Enforce)
        .expect("create state directory");
    assert_eq!(read_permission_bits(&parent), PRIVATE_DIRECTORY_MODE);
    assert_eq!(read_permission_bits(&state_dir), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn enforce_tightens_existing_directory_mode() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join("existing");
    fs::create_dir(&state_dir).expect("create existing directory");
    fs::set_permissions(
        &state_dir,
        fs::Permissions::from_mode(EXISTING_DIRECTORY_MODE),
    )
    .expect("set existing mode");
    ensure_private_directory(&state_dir, PrivateDirectoryPolicy::Enforce)
        .expect("enforce private directory");
    assert_eq!(read_permission_bits(&state_dir), PRIVATE_DIRECTORY_MODE);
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
    let state_dir = directory.path().join("state");
    ensure_private_directory(&state_dir, PrivateDirectoryPolicy::EnforceNoLink)
        .expect("create directory");
    assert_eq!(read_permission_bits(&state_dir), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn enforce_no_link_requires_existing_parent() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state_dir = directory.path().join("missing/state");
    let error = ensure_private_directory(&state_dir, PrivateDirectoryPolicy::EnforceNoLink)
        .expect_err("missing parent directory");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn enforce_no_link_rejects_symlink_directory() {
    let directory = tempfile::tempdir().expect("temp dir");
    let target = directory.path().join(PRIVATE_DIRECTORY_SYMLINK_TARGET_NAME);
    fs::create_dir(&target).expect("create symlink target");
    let link = directory.path().join("state");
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

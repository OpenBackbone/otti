//! Private file and directory helpers shared by the Otti binaries.

use std::ffi::OsStr;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

use crate::constant::{
    PRIVATE_DIRECTORY_MODE, PRIVATE_DIRECTORY_SYMLINK_MESSAGE, PRIVATE_FILE_MODE,
    STATE_FILE_NAME_MISSING_MESSAGE, STATE_FILE_TEMP_RANDOM_BYTES, STATE_FILE_TEMP_SUFFIX,
    STATE_PATH_NOT_DIRECTORY_MESSAGE,
};

/// Policy for ensuring a private directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivateDirectoryPolicy {
    /// Creates missing directories with mode `0700` regardless of umask; an
    /// existing directory keeps its mode.
    CreateOnly,
    /// Ensures `path` is a directory with mode `0700`, creating missing
    /// parents with mode `0700`.
    Enforce,
    /// Ensures `path` is a directory with mode `0700`, creating only `path`
    /// itself; a missing parent or a symbolic link is an error.
    EnforceNoLink,
}

/// Atomically and durably writes `contents` to `path` with mode `0600`,
/// leaving no partial file behind on failure.
pub fn write_private_file(path: &Path, contents: &str) -> io::Result<()> {
    let Some(file_name) = path.file_name() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            STATE_FILE_NAME_MISSING_MESSAGE,
        ));
    };
    let temp_path = path.with_file_name(build_temp_file_name(file_name)?);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(PRIVATE_FILE_MODE)
        .open(&temp_path)?;
    let write_result = write_private_temp_file(&mut file, contents);
    drop(file);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }
    if let Err(error) = fs::rename(&temp_path, path) {
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }
    sync_parent_directory(path)
}

/// Ensures the directory at `path` exists according to `policy`.
pub fn ensure_private_directory(path: &Path, policy: PrivateDirectoryPolicy) -> io::Result<()> {
    match policy {
        PrivateDirectoryPolicy::CreateOnly => ensure_directory_keeping_existing_mode(path),
        PrivateDirectoryPolicy::Enforce => ensure_directory_enforcing_mode(path),
        PrivateDirectoryPolicy::EnforceNoLink => ensure_directory_without_links(path),
    }
}

fn build_temp_file_name(file_name: &OsStr) -> io::Result<std::ffi::OsString> {
    let mut bytes = [0_u8; STATE_FILE_TEMP_RANDOM_BYTES];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    let random_suffix = base16ct::lower::encode_string(&bytes);
    let mut temp_name = file_name.to_os_string();
    temp_name.push(STATE_FILE_TEMP_SUFFIX);
    temp_name.push(random_suffix);
    Ok(temp_name)
}

fn write_private_temp_file(file: &mut File, contents: &str) -> io::Result<()> {
    file.set_permissions(fs::Permissions::from_mode(PRIVATE_FILE_MODE))?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()
}

fn sync_parent_directory(path: &Path) -> io::Result<()> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    if parent.as_os_str().is_empty() {
        return Ok(());
    }
    File::open(parent)?.sync_all()
}

fn ensure_directory_keeping_existing_mode(path: &Path) -> io::Result<()> {
    match fs::metadata(path) {
        Ok(metadata) => verify_directory(metadata),
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new()
                .recursive(true)
                .mode(PRIVATE_DIRECTORY_MODE)
                .create(path)?;
            verify_directory(fs::metadata(path)?)?;
            set_private_directory_mode(path)
        }
        Err(source) => Err(source),
    }
}

fn ensure_directory_enforcing_mode(path: &Path) -> io::Result<()> {
    match fs::metadata(path) {
        Ok(metadata) => verify_directory(metadata)?,
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new()
                .recursive(true)
                .mode(PRIVATE_DIRECTORY_MODE)
                .create(path)?;
        }
        Err(source) => return Err(source),
    }
    set_private_directory_mode(path)
}

fn ensure_directory_without_links(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    PRIVATE_DIRECTORY_SYMLINK_MESSAGE,
                ));
            }
            verify_directory(metadata)?;
            set_private_directory_mode(path)
        }
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new()
                .mode(PRIVATE_DIRECTORY_MODE)
                .create(path)?;
            set_private_directory_mode(path)
        }
        Err(source) => Err(source),
    }
}

fn verify_directory(metadata: fs::Metadata) -> io::Result<()> {
    if metadata.is_dir() {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::NotADirectory,
        STATE_PATH_NOT_DIRECTORY_MESSAGE,
    ))
}

fn set_private_directory_mode(path: &Path) -> io::Result<()> {
    fs::set_permissions(path, fs::Permissions::from_mode(PRIVATE_DIRECTORY_MODE))
}

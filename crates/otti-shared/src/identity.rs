//! Shared weak identity and machine ID helpers for the Otti binaries.

use std::io;
use std::path::{Path, PathBuf};

use otti_api::constant::{NODE_IDENTITY_HEX_LENGTH, UNINITIALIZED_MACHINE_ID};

use crate::constant::{
    IDENTITY_PATH_MISSING_PARENT_MESSAGE, LOWERCASE_HEX_FIRST_BYTE, LOWERCASE_HEX_LAST_BYTE,
    WEAK_IDENTITY_BYTES,
};
use crate::generate_lowercase_hex;
use crate::private_file::{
    PrivateDirectoryPolicy, ensure_private_directory, read_private_file, write_private_file,
};

/// Errors resolving or persisting a weak identity.
#[derive(Debug, thiserror::Error)]
pub enum IdentityError {
    /// A file or directory operation failed.
    #[error("I/O error at {path}: {source}")]
    Io {
        /// Path whose operation failed.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The operating system random source failed.
    #[error("random source failed: {0}")]
    Random(#[from] getrandom::Error),
    /// The persisted identity file has unusable contents.
    #[error("persisted identity file {path} is invalid")]
    InvalidPersistedIdentity {
        /// Path of the invalid identity file.
        path: PathBuf,
    },
}

/// Parses a machine ID file's contents, returning the trimmed slice unless it
/// is empty or uninitialized.
pub fn parse_machine_id(contents: &str) -> Option<&str> {
    let trimmed = contents.trim();
    if trimmed.is_empty() || trimmed.as_bytes() == UNINITIALIZED_MACHINE_ID {
        return None;
    }
    Some(trimmed)
}

/// Returns whether `value` is exactly `length` lowercase hexadecimal digits.
pub fn is_lowercase_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value.bytes().all(|byte| {
            byte.is_ascii_digit()
                || (LOWERCASE_HEX_FIRST_BYTE..=LOWERCASE_HEX_LAST_BYTE).contains(&byte)
        })
}

/// Returns whether `value` is a valid persisted identity of
/// `NODE_IDENTITY_HEX_LENGTH` lowercase hexadecimal digits.
pub fn is_valid_persisted_identity(value: &str) -> bool {
    is_lowercase_hex(value, NODE_IDENTITY_HEX_LENGTH)
}

/// Loads the valid persisted weak identity at `identity_path`, or `None` when
/// the file is missing.
pub fn load_weak_identity(identity_path: &Path) -> Result<Option<String>, IdentityError> {
    match read_private_file(identity_path) {
        Ok(contents) => {
            let value = contents.trim();
            if is_valid_persisted_identity(value) {
                Ok(Some(value.to_owned()))
            } else {
                Err(IdentityError::InvalidPersistedIdentity {
                    path: identity_path.to_path_buf(),
                })
            }
        }
        Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) if source.kind() == io::ErrorKind::InvalidData => {
            Err(IdentityError::InvalidPersistedIdentity {
                path: identity_path.to_path_buf(),
            })
        }
        Err(source) => Err(IdentityError::Io {
            path: identity_path.to_path_buf(),
            source,
        }),
    }
}

/// Loads the valid persisted weak identity at `identity_path`, or creates a
/// random one with mode `0600` under `directory_policy`.
pub fn load_or_create_weak_identity(
    identity_path: &Path,
    directory_policy: PrivateDirectoryPolicy,
) -> Result<String, IdentityError> {
    if let Some(identity) = load_weak_identity(identity_path)? {
        return Ok(identity);
    }
    create_weak_identity(identity_path, directory_policy)
}

fn create_weak_identity(
    identity_path: &Path,
    directory_policy: PrivateDirectoryPolicy,
) -> Result<String, IdentityError> {
    let directory = get_identity_parent_directory(identity_path)?;
    ensure_private_directory(directory, directory_policy).map_err(|source| IdentityError::Io {
        path: directory.to_path_buf(),
        source,
    })?;
    let identity = generate_lowercase_hex(WEAK_IDENTITY_BYTES)?;
    write_private_file(identity_path, &identity).map_err(|source| IdentityError::Io {
        path: identity_path.to_path_buf(),
        source,
    })?;
    Ok(identity)
}

fn get_identity_parent_directory(identity_path: &Path) -> Result<&Path, IdentityError> {
    let directory = identity_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    let Some(directory) = directory else {
        return Err(IdentityError::Io {
            path: identity_path.to_path_buf(),
            source: io::Error::new(
                io::ErrorKind::InvalidInput,
                IDENTITY_PATH_MISSING_PARENT_MESSAGE,
            ),
        });
    };
    Ok(directory)
}

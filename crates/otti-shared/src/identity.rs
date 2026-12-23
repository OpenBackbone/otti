//! Shared weak identity and machine ID helpers for the Otti binaries.

use std::path::{Path, PathBuf};

use crate::private_file::PrivateDirectoryPolicy;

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
pub fn parse_machine_id(_contents: &str) -> Option<&str> {
    todo!()
}

/// Returns whether `value` is exactly `length` lowercase hexadecimal digits.
pub fn is_lowercase_hex(_value: &str, _length: usize) -> bool {
    todo!()
}

/// Returns whether `value` is a valid persisted identity of
/// `NODE_IDENTITY_HEX_LENGTH` lowercase hexadecimal digits.
pub fn is_valid_persisted_identity(_value: &str) -> bool {
    todo!()
}

/// Loads the valid persisted weak identity at `identity_path`, or creates a
/// random one with mode `0600` under `directory_policy`.
pub fn load_or_create_weak_identity(
    _identity_path: &Path,
    _directory_policy: PrivateDirectoryPolicy,
) -> Result<String, IdentityError> {
    todo!()
}

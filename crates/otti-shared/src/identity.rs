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

/// Parses a machine ID file's contents, trimming whitespace and rejecting
/// empty or uninitialized values.
pub fn parse_machine_id(_contents: &str) -> Option<Vec<u8>> {
    todo!()
}

/// Returns whether `byte` is an ASCII lowercase hexadecimal letter.
pub fn is_lowercase_hex_byte(_byte: u8) -> bool {
    todo!()
}

/// Returns whether `value` is a 32-character lowercase hexadecimal identity.
pub fn is_valid_persisted_identity(_value: &str) -> bool {
    todo!()
}

/// Builds the path of an identity file named `file_name` inside `directory`.
pub fn get_identity_path(_directory: &Path, _file_name: &str) -> PathBuf {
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

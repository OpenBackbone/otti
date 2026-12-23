//! Private file, directory and token-file helpers shared by the Otti binaries.

use std::io;
use std::path::{Path, PathBuf};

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

/// Errors reading a bearer token file.
#[derive(Debug, thiserror::Error)]
pub enum TokenFileError {
    /// A file operation failed.
    #[error("I/O error at {path}: {source}")]
    Io {
        /// Path whose operation failed.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },
    /// The token file is empty or whitespace-only.
    #[error("token file {path} is empty")]
    Empty {
        /// Path of the empty token file.
        path: PathBuf,
    },
    /// The token file contains whitespace inside the token.
    #[error("token file {path} contains whitespace")]
    ContainsWhitespace {
        /// Path of the token file containing whitespace.
        path: PathBuf,
    },
}

/// Atomically and durably writes `contents` to `path` with mode `0600`,
/// leaving no partial file behind on failure.
pub fn write_private_file(_path: &Path, _contents: &str) -> io::Result<()> {
    todo!()
}

/// Ensures the directory at `path` exists according to `policy`.
pub fn ensure_private_directory(_path: &Path, _policy: PrivateDirectoryPolicy) -> io::Result<()> {
    todo!()
}

/// Reads a private regular file through one descriptor, rejecting symlinks,
/// non-regular files and any group or other permission bit.
pub fn read_private_file(_path: &Path) -> io::Result<String> {
    todo!()
}

/// Reads and trims the bearer token from `path`, rejecting empty tokens and
/// tokens containing whitespace.
pub fn read_token_file(_path: &Path) -> Result<String, TokenFileError> {
    todo!()
}

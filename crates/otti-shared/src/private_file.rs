//! Private file, directory and token-file helpers shared by the Otti binaries.

use std::io;
use std::path::{Path, PathBuf};

pub use otti_api::{PrivateDirectoryPolicy, ensure_private_directory, write_private_file};

// The build PR reads private files through rustix; keep the dependency wired now.
use rustix as _;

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

/// Reads a private regular file through one descriptor, rejecting symlinks,
/// non-regular files and any group or other permission bit
/// (`mode & 0o077 != 0`); owner execute is allowed. This intentionally
/// replaces the CLI's current exact-`0600` check, while written private files
/// stay `0600`.
pub fn read_private_file(_path: &Path) -> io::Result<String> {
    todo!()
}

/// Reads and trims the bearer token from `path`, rejecting empty tokens and
/// tokens containing whitespace.
pub fn read_token_file(_path: &Path) -> Result<String, TokenFileError> {
    todo!()
}

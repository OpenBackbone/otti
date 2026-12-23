//! Private file and directory helpers shared by the Otti binaries.

use std::io;
use std::path::Path;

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
pub fn write_private_file(_path: &Path, _contents: &str) -> io::Result<()> {
    todo!()
}

/// Ensures the directory at `path` exists according to `policy`.
pub fn ensure_private_directory(_path: &Path, _policy: PrivateDirectoryPolicy) -> io::Result<()> {
    todo!()
}

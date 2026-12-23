//! Private file and directory helpers shared by the Otti binaries.

use std::io;
use std::path::Path;

/// Policy for symbolic links encountered while ensuring a private directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectoryLinkPolicy {
    /// Create missing directories recursively, including missing parent
    /// directories with mode `0700`, follow symbolic links, and verify that
    /// the resulting path is a directory.
    Follow,
    /// Create at most one directory level and reject a path that is a symbolic
    /// link.
    RejectLink,
}

/// Writes `contents` to `path` atomically with mode `0600`.
///
/// A random temporary name in the same directory is created with
/// `create_new(true)` and mode `0600`, written in full and synced, then
/// renamed over `path`, and finally the parent directory is synced. The
/// temporary file is removed if writing or renaming fails.
pub fn write_private_file(_path: &Path, _contents: &str) -> io::Result<()> {
    todo!()
}

/// Ensures the directory at `path` exists with mode `0700`, applying mode
/// `0700` to an existing directory at `path`.
///
/// `policy` selects how directories and symbolic links are handled:
/// `DirectoryLinkPolicy::Follow` creates missing directories recursively,
/// including missing parent directories with mode `0700`, follows symbolic
/// links, and verifies that the resulting path is a directory;
/// `DirectoryLinkPolicy::RejectLink` creates at most one directory level and
/// rejects a symbolic link. Both policies always enforce mode `0700` on
/// `path`.
pub fn ensure_private_directory(_path: &Path, _policy: DirectoryLinkPolicy) -> io::Result<()> {
    todo!()
}

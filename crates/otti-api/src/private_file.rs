//! Private file and directory helpers shared by the Otti binaries.

use std::io;
use std::path::Path;

/// Policy for creating and securing a private directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivateDirectoryPolicy {
    /// Matches the CLI state-directory behavior (`ensure_state_directory`):
    /// create missing directories recursively, including missing parent
    /// directories with mode `0700`, follow symbolic links, verify that the
    /// resulting path is a directory, and leave the mode of an existing
    /// directory at `path` unchanged.
    CreateOnly,
    /// Matches the agent state-directory behavior (`create_private_directory`):
    /// create missing directories recursively, including missing parent
    /// directories with mode `0700`, follow symbolic links, verify that the
    /// resulting path is a directory, and always apply mode `0700` to `path`.
    Enforce,
    /// Matches the CLI proxy-directory behavior (`ensure_proxy_directory`):
    /// create `path` if missing without creating missing parents, reject a
    /// symbolic link at `path`, verify that it is a directory, and always
    /// apply mode `0700` to `path`.
    EnforceNoLink,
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

/// Ensures the directory at `path` exists under `policy`.
///
/// `PrivateDirectoryPolicy::CreateOnly` creates missing directories
/// recursively, including missing parent directories with mode `0700`,
/// follows symbolic links, verifies that `path` is a directory, and leaves
/// the mode of an existing directory at `path` unchanged.
/// `PrivateDirectoryPolicy::Enforce` creates missing directories recursively,
/// including missing parent directories with mode `0700`, follows symbolic
/// links, verifies that `path` is a directory, and always applies mode `0700`
/// to `path`. `PrivateDirectoryPolicy::EnforceNoLink` creates `path` if
/// missing without creating missing parents, rejects a symbolic link at
/// `path`, verifies that it is a directory, and always applies mode `0700` to
/// `path`.
pub fn ensure_private_directory(_path: &Path, _policy: PrivateDirectoryPolicy) -> io::Result<()> {
    todo!()
}

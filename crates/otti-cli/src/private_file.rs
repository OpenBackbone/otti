//! Private file and directory helpers shared by CLI state and configuration.

use std::io;
use std::path::Path;

// used by the build PR
#[allow(dead_code)]
/// Writes `contents` to `path` atomically with mode `0600`.
pub(crate) fn write_private_file(_path: &Path, _contents: &str) -> io::Result<()> {
    todo!()
}

// used by the build PR
#[allow(dead_code)]
/// Ensures the directory at `path` exists with mode `0700`.
pub(crate) fn ensure_private_directory(_path: &Path) -> io::Result<()> {
    todo!()
}

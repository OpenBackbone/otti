//! Private file and directory helpers shared by the Otti binaries.

use std::io;
use std::path::Path;

/// Writes `contents` to `path` atomically with mode `0600`.
pub fn write_private_file(_path: &Path, _contents: &str) -> io::Result<()> {
    todo!()
}

/// Ensures the directory at `path` exists with mode `0700`.
pub fn ensure_private_directory(_path: &Path) -> io::Result<()> {
    todo!()
}

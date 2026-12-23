//! Scripted HTTP server and helpers for integration tests.

pub mod constant;
mod fake_server;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::constant::PERMISSION_BITS_MASK;

pub use fake_server::ScriptedHttpServer;

/// Returns the Unix permission bits of `path`.
pub fn get_mode(path: &Path) -> u32 {
    std::fs::metadata(path)
        .expect("path metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS_MASK
}

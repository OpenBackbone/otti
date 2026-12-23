//! Scripted HTTP server and helpers for integration tests.

pub mod constant;
mod fake_server;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use otti_api::constant::{
    AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_NAME, AUTHORIZATION_HEADER_SEPARATOR,
    PERMISSION_BITS_MASK,
};

use crate::constant::HTTP_HEADER_NAME_VALUE_SEPARATOR;

pub use fake_server::ScriptedHttpServer;

/// Returns the Unix permission bits of `path`.
pub fn get_mode(path: &Path) -> u32 {
    std::fs::metadata(path)
        .expect("path metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS_MASK
}

/// Asserts that `request` carries the bearer `token`.
pub fn assert_bearer_authorization(request: &str, token: &str) {
    let expected = [
        AUTHORIZATION_HEADER_NAME,
        HTTP_HEADER_NAME_VALUE_SEPARATOR,
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        token,
    ]
    .concat();
    assert!(
        request.contains(&expected),
        "request must carry bearer token"
    );
}

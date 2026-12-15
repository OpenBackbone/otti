//! The committed OpenAPI document exposes the token and join paths.

mod common;

use otti_server::build_openapi;
use otti_server::constant::{JOIN_PATH, JOIN_TOKENS_PATH, TOKEN_DELETE_PATH, TOKENS_PATH};

#[test]
fn openapi_document_contains_auth_paths() {
    let document = serde_json::to_value(build_openapi()).expect("serialize OpenAPI");
    let paths = document
        .get("paths")
        .and_then(|paths| paths.as_object())
        .expect("paths object");
    for path in [JOIN_PATH, JOIN_TOKENS_PATH, TOKENS_PATH, TOKEN_DELETE_PATH] {
        assert!(
            paths.contains_key(path),
            "OpenAPI document must expose {path}"
        );
    }
}

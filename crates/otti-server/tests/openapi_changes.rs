//! The committed OpenAPI document exposes the coordination change paths.

mod common;

use otti_server::build_openapi;
use otti_server::constant::{
    CHANGE_ABANDON_PATH, CHANGE_CLOSE_PATH, CHANGE_PATH, CHANGE_RENEW_PATH, CHANGES_PATH,
};

#[test]
fn openapi_document_contains_change_paths() {
    let document = serde_json::to_value(build_openapi()).expect("serialize OpenAPI");
    let paths = document
        .get("paths")
        .and_then(|paths| paths.as_object())
        .expect("paths object");
    for path in [
        CHANGES_PATH,
        CHANGE_PATH,
        CHANGE_RENEW_PATH,
        CHANGE_CLOSE_PATH,
        CHANGE_ABANDON_PATH,
    ] {
        assert!(
            paths.contains_key(path),
            "OpenAPI document must expose {path}"
        );
    }
}

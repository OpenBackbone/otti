//! The committed `openapi.json` matches the generated document.

mod common;

use common::constant::{OPENAPI_FILE_PATH, OPENAPI_UPDATE_ENVIRONMENT_VARIABLE};
use otti_server::build_openapi;
use otti_server::constant::META_PATH;

#[test]
fn generated_openapi_matches_committed_file() {
    let generated = serde_json::to_string_pretty(&build_openapi()).expect("serialize OpenAPI");
    let content = format!("{generated}\n");
    if std::env::var_os(OPENAPI_UPDATE_ENVIRONMENT_VARIABLE).is_some() {
        std::fs::write(OPENAPI_FILE_PATH, content).expect("write openapi.json");
        return;
    }
    let committed = std::fs::read_to_string(OPENAPI_FILE_PATH).expect("read openapi.json");
    assert_eq!(
        committed, content,
        "openapi.json is out of date; regenerate it with {OPENAPI_UPDATE_ENVIRONMENT_VARIABLE}=1 cargo test -p otti-server openapi"
    );
}

#[test]
fn openapi_document_contains_meta_path() {
    let document = serde_json::to_value(build_openapi()).expect("serialize OpenAPI");
    let paths = document
        .get("paths")
        .and_then(|paths| paths.as_object())
        .expect("paths object");
    assert!(
        paths.contains_key(META_PATH),
        "OpenAPI document must expose {META_PATH}"
    );
}

//! The committed OpenAPI document exposes the report ingestion paths.

mod common;

use otti_server::build_openapi;
use otti_server::constant::{HEARTBEAT_PATH, LEAVING_PATH, REPORTS_PATH};

#[test]
fn openapi_document_contains_report_paths() {
    let document = serde_json::to_value(build_openapi()).expect("serialize OpenAPI");
    let paths = document
        .get("paths")
        .and_then(|paths| paths.as_object())
        .expect("paths object");
    for path in [REPORTS_PATH, HEARTBEAT_PATH, LEAVING_PATH] {
        assert!(
            paths.contains_key(path),
            "OpenAPI document must expose {path}"
        );
    }
}

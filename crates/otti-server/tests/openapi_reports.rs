//! The committed OpenAPI document exposes the report ingestion paths.

mod common;

use axum::http::StatusCode;
use otti_api::constant::{PROBLEM_CODE_METADATA_TOO_LARGE, PROBLEM_CODE_UNSUPPORTED_REPORT_FORMAT};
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

#[test]
fn openapi_report_problem_descriptions_name_new_codes() {
    let document = serde_json::to_value(build_openapi()).expect("serialize OpenAPI");
    let responses = document
        .get("paths")
        .and_then(|paths| paths.get(REPORTS_PATH))
        .and_then(|path| path.get("post"))
        .and_then(|post| post.get("responses"))
        .expect("report responses");
    let bad_request_key = StatusCode::BAD_REQUEST.as_u16().to_string();
    let bad_request = responses
        .get(bad_request_key.as_str())
        .and_then(|response| response.get("description"))
        .and_then(|description| description.as_str())
        .expect("report bad request description");
    assert!(
        bad_request.contains(PROBLEM_CODE_UNSUPPORTED_REPORT_FORMAT),
        "400 description must name {PROBLEM_CODE_UNSUPPORTED_REPORT_FORMAT}"
    );
    let payload_too_large_key = StatusCode::PAYLOAD_TOO_LARGE.as_u16().to_string();
    let payload_too_large = responses
        .get(payload_too_large_key.as_str())
        .and_then(|response| response.get("description"))
        .and_then(|description| description.as_str())
        .expect("report payload too large description");
    assert!(
        payload_too_large.contains(PROBLEM_CODE_METADATA_TOO_LARGE),
        "413 description must name {PROBLEM_CODE_METADATA_TOO_LARGE}"
    );
}

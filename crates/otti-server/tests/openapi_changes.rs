//! The committed OpenAPI document exposes the coordination change paths.

mod common;

use common::constant::{
    BLAST_RADIUS_SOURCE_SCHEMA, CHANGE_OPEN_RESPONSE_SCHEMA, CHANGE_OPEN_RESPONSE_SCHEMA_POINTER,
};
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

#[test]
fn openapi_document_registers_change_open_response_schemas() {
    let document = serde_json::to_value(build_openapi()).expect("serialize OpenAPI");
    let schemas = document
        .pointer("/components/schemas")
        .and_then(|schemas| schemas.as_object())
        .expect("schemas object");
    for schema in [CHANGE_OPEN_RESPONSE_SCHEMA, BLAST_RADIUS_SOURCE_SCHEMA] {
        assert!(
            schemas.contains_key(schema),
            "OpenAPI document must register schema {schema}"
        );
    }
    let created_schema = document
        .pointer(CHANGE_OPEN_RESPONSE_SCHEMA_POINTER)
        .and_then(|reference| reference.as_str())
        .expect("POST /v1/changes 201 schema reference");
    assert!(
        created_schema.ends_with(CHANGE_OPEN_RESPONSE_SCHEMA),
        "POST /v1/changes 201 must return {CHANGE_OPEN_RESPONSE_SCHEMA}"
    );
}

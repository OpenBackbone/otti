//! The committed OpenAPI document exposes the read and identity paths.

mod common;

use otti_server::build_openapi;
use otti_server::constant::{
    CHECK_PATH, CONFLICT_RESOLVE_PATH, GRAPH_PATH, IDENTITY_LINK_DELETE_PATH, IDENTITY_LINKS_PATH,
    IMPACT_PATH, NODES_PATH,
};

#[test]
fn openapi_document_contains_read_and_identity_paths() {
    let document = serde_json::to_value(build_openapi()).expect("serialize OpenAPI");
    let paths = document
        .get("paths")
        .and_then(|paths| paths.as_object())
        .expect("paths object");
    for path in [
        GRAPH_PATH,
        NODES_PATH,
        IMPACT_PATH,
        CHECK_PATH,
        IDENTITY_LINKS_PATH,
        IDENTITY_LINK_DELETE_PATH,
        CONFLICT_RESOLVE_PATH,
    ] {
        assert!(
            paths.contains_key(path),
            "OpenAPI document must expose {path}"
        );
    }
}

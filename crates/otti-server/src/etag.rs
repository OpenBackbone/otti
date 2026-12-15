//! Strong entity tags and `If-None-Match` matching for cacheable read
//! responses.

use axum::http::HeaderMap;
use axum::response::Response;
use serde::Serialize;

/// Formats `revision` as a strong entity tag.
pub fn build_entity_tag(revision: &str) -> String {
    let _ = revision;
    todo!()
}

/// Returns whether any `If-None-Match` value in `header` matches `entity_tag`
/// under RFC 9110 weak comparison.
pub fn matches_if_none_match(header: &HeaderMap, entity_tag: &str) -> bool {
    let _ = (header, entity_tag);
    todo!()
}

/// Returns a JSON response carrying `entity_tag` as `ETag`, or an empty `304`
/// when the request's `If-None-Match` matches it.
pub fn build_json_response_with_etag<Value: Serialize>(
    request_headers: &HeaderMap,
    entity_tag: &str,
    value: Value,
) -> Response {
    let _ = (request_headers, entity_tag, value);
    todo!()
}

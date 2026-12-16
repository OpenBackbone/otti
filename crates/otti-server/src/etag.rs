//! Strong entity tags and `If-None-Match` matching for cacheable read
//! responses.

use axum::Json;
use axum::http::header::{ETAG, IF_NONE_MATCH, VARY};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::constant::{
    ENTITY_TAG_QUOTE, ENTITY_TAG_WEAK_PREFIX, IF_NONE_MATCH_ANY, IF_NONE_MATCH_LIST_SEPARATOR,
    VARY_AUTHORIZATION,
};

/// Strips the weak prefix from an entity tag, leaving its opaque quoted value.
fn strip_weak_prefix(entity_tag: &str) -> &str {
    entity_tag
        .strip_prefix(ENTITY_TAG_WEAK_PREFIX)
        .unwrap_or(entity_tag)
}

/// Splits an `If-None-Match` list on commas outside quoted entity tags.
fn split_entity_tag_list(value: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut in_quotes = false;
    for (index, character) in value.char_indices() {
        if character == ENTITY_TAG_QUOTE {
            in_quotes = !in_quotes;
            continue;
        }
        let is_separator = character == IF_NONE_MATCH_LIST_SEPARATOR && !in_quotes;
        if is_separator {
            parts.push(&value[start..index]);
            start = index + character.len_utf8();
        }
    }
    parts.push(&value[start..]);
    parts
}

/// Formats `revision` as a strong entity tag.
pub fn build_entity_tag(revision: &str) -> String {
    format!("{ENTITY_TAG_QUOTE}{revision}{ENTITY_TAG_QUOTE}")
}

/// Returns whether any `If-None-Match` value in `header` matches `entity_tag`
/// under RFC 9110 weak comparison.
pub fn matches_if_none_match(header: &HeaderMap, entity_tag: &str) -> bool {
    let entity_tag = strip_weak_prefix(entity_tag);
    for value in header.get_all(IF_NONE_MATCH) {
        let Ok(value) = value.to_str() else {
            continue;
        };
        for candidate in split_entity_tag_list(value) {
            let candidate = candidate.trim();
            if candidate == IF_NONE_MATCH_ANY {
                return true;
            }
            if strip_weak_prefix(candidate) == entity_tag {
                return true;
            }
        }
    }
    false
}

/// Returns a JSON response carrying `entity_tag` as `ETag`, or an empty `304`
/// when the request's `If-None-Match` matches it.
pub fn build_json_response_with_etag<Value: Serialize>(
    request_headers: &HeaderMap,
    entity_tag: &str,
    value: Value,
) -> Response {
    let header_value =
        HeaderValue::from_str(entity_tag).expect("entity tag is a valid HTTP header value");
    if matches_if_none_match(request_headers, entity_tag) {
        let mut response = StatusCode::NOT_MODIFIED.into_response();
        response.headers_mut().insert(ETAG, header_value);
        response
            .headers_mut()
            .insert(VARY, HeaderValue::from_static(VARY_AUTHORIZATION));
        return response;
    }
    let mut response = Json(value).into_response();
    response.headers_mut().insert(ETAG, header_value);
    response
        .headers_mut()
        .insert(VARY, HeaderValue::from_static(VARY_AUTHORIZATION));
    response
}

//! Shared constants and helpers for the integration tests.

// Each test binary uses a different subset of the shared constants and helpers.
#![allow(dead_code)]
pub mod constant;

use std::path::PathBuf;
use std::sync::Arc;

use crate::common::constant::{
    FIXED_NOW_SECONDS, FIXED_SERVER_BOOT_SECONDS, JSON_CONTENT_TYPE, TEST_STATE_DIRECTORY,
};
use axum::Router;
use axum::body::Body;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderName, Method, Request, StatusCode};
use axum::response::Response;
use http_body_util::BodyExt;
use otti_api::constant::PROBLEM_CONTENT_TYPE;
use otti_api::{Problem, Timestamp};
use otti_core::config::Config;
use otti_core::store::Store;
use otti_server::config::ServerConfig;
use otti_server::constant::{
    AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_SEPARATOR, DEFAULT_BIND_ADDRESS,
    DEFAULT_MAX_REQUEST_BODY_BYTES, SERVER_CONFIG_FORMAT,
};
use otti_server::router::build_router;
use otti_server::state::{AppState, Clock};
use tower::ServiceExt;

/// Clock fixed at the test `now`, so handlers and tests share one time.
struct FixedClock {
    /// The time returned by [`Clock::get_now`].
    now: Timestamp,
}

impl Clock for FixedClock {
    fn get_now(&self) -> Timestamp {
        self.now
    }
}

/// Returns the timestamp at `seconds` since the Unix epoch.
pub fn build_test_timestamp(seconds: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::from_unix_timestamp(seconds).expect("valid timestamp"))
}

/// Builds a server config for tests with the given state directory.
pub fn build_test_config(state_dir: PathBuf) -> ServerConfig {
    ServerConfig {
        format: SERVER_CONFIG_FORMAT,
        bind_address: DEFAULT_BIND_ADDRESS,
        state_dir,
        core: Config::default(),
        max_request_body_bytes: DEFAULT_MAX_REQUEST_BODY_BYTES,
    }
}

/// Builds handler state with the given config, an in-memory store and a fixed
/// clock.
pub fn build_test_state_with_config(config: ServerConfig) -> AppState {
    let store =
        Store::open_in_memory_with_config(config.core.clone()).expect("open in-memory store");
    let clock = FixedClock {
        now: build_test_timestamp(FIXED_NOW_SECONDS),
    };
    AppState::build(
        Arc::new(store),
        config,
        Arc::new(clock),
        build_test_timestamp(FIXED_SERVER_BOOT_SECONDS),
    )
}

/// Builds handler state backed by an in-memory store and a fixed clock.
pub fn build_test_state() -> AppState {
    let config = build_test_config(PathBuf::from(TEST_STATE_DIRECTORY));
    build_test_state_with_config(config)
}

/// Builds handler state from an existing store and a fixed clock at
/// `now_seconds`; `config` is stored on the state only, so state and store
/// configuration can differ.
pub fn build_test_state_with_store(
    store: Arc<Store>,
    config: ServerConfig,
    now_seconds: i64,
) -> AppState {
    let clock = FixedClock {
        now: build_test_timestamp(now_seconds),
    };
    AppState::build(
        store,
        config,
        Arc::new(clock),
        build_test_timestamp(FIXED_SERVER_BOOT_SECONDS),
    )
}

/// Sends one request through `router` in process and returns the response.
pub async fn send_router_request(
    router: Router,
    method: Method,
    uri: &str,
    body: Body,
) -> Response {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(body)
        .expect("valid request");
    router.oneshot(request).await.expect("router response")
}

/// Sends one API request through a router clone and returns the full response.
pub async fn send_api_request(
    router: Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    json_body: Option<serde_json::Value>,
) -> Response {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header(
            AUTHORIZATION,
            format!("{AUTHORIZATION_BEARER_SCHEME}{AUTHORIZATION_HEADER_SEPARATOR}{token}"),
        );
    }
    let body = match json_body {
        Some(value) => {
            builder = builder.header(CONTENT_TYPE, JSON_CONTENT_TYPE);
            Body::from(serde_json::to_vec(&value).expect("serialize JSON body"))
        }
        None => Body::empty(),
    };
    let request = builder.body(body).expect("valid request");
    router.oneshot(request).await.expect("router response")
}

/// Parses a JSON request fixture into a value for [`send_api_request`].
pub fn parse_json_fixture(fixture: &str) -> serde_json::Value {
    serde_json::from_str(fixture).expect("valid JSON fixture")
}

/// Serializes a wire request type into a value for [`send_api_request`].
pub fn serialize_request<Request: serde::Serialize>(request: &Request) -> serde_json::Value {
    serde_json::to_value(request).expect("serialize request")
}

/// Reads an error response asserted to be an RFC 9457 problem and returns its
/// status and body.
pub async fn read_problem_response(response: Response) -> (StatusCode, Problem) {
    let (status, headers, body) = read_response(response).await;
    assert_eq!(
        headers
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some(PROBLEM_CONTENT_TYPE)
    );
    let problem: Problem = serde_json::from_slice(&body).expect("problem JSON");
    (status, problem)
}
/// Sends one request through the test router in process.
pub async fn send_request(method: Method, uri: &str) -> Response {
    let router = build_router(build_test_state());
    send_router_request(router, method, uri, Body::empty()).await
}

/// Sends one GET request through the router in process.
pub async fn send_get_request(uri: &str) -> Response {
    send_request(Method::GET, uri).await
}

/// Asserts a response header has the expected text value.
pub fn assert_response_header(headers: &HeaderMap, name: HeaderName, expected: &str) {
    assert_eq!(
        headers
            .get(name)
            .expect("response header")
            .to_str()
            .expect("text header"),
        expected
    );
}

/// Reads the status, headers and bytes of a response body.
pub async fn read_response(response: Response) -> (StatusCode, HeaderMap, Vec<u8>) {
    let status = response.status();
    let headers = response.headers().clone();
    let body = response
        .into_body()
        .collect()
        .await
        .expect("collect response body")
        .to_bytes()
        .to_vec();
    (status, headers, body)
}

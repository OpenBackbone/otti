//! Shared constants and helpers for the integration tests.

// Each test binary uses a different subset of the shared constants and helpers.
#![allow(dead_code)]
pub mod constant;

use std::path::PathBuf;
use std::sync::Arc;

use crate::common::constant::{FIXED_NOW_SECONDS, FIXED_SERVER_BOOT_SECONDS, TEST_STATE_DIRECTORY};
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, HeaderName, Method, Request, StatusCode};
use axum::response::Response;
use http_body_util::BodyExt;
use otti_api::Timestamp;
use otti_core::config::Config;
use otti_core::store::Store;
use otti_server::config::ServerConfig;
use otti_server::constant::{
    DEFAULT_BIND_ADDRESS, DEFAULT_MAX_REQUEST_BODY_BYTES, SERVER_CONFIG_FORMAT,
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
    let store = Store::open_in_memory().expect("open in-memory store");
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

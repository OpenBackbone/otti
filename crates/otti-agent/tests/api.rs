//! API client error classification and construction.

mod common;

use std::net::TcpListener;

use common::constant::*;
use otti_agent::api::{AgentApi, AgentApiClient, ApiError, classify_http_error};
use otti_api::constant::{PROBLEM_CODE_INTERNAL, PROBLEM_CODE_UNAUTHORIZED};
use otti_api::{JoinRequest, Problem};
use otti_shared::constant::{
    API_CONNECT_TIMEOUT_SECONDS, API_GLOBAL_TIMEOUT_SECONDS, API_READ_TIMEOUT_SECONDS,
    FALLBACK_PROBLEM_DETAIL_MAX_LENGTH, FALLBACK_PROBLEM_TITLE, HTTP_STATUS_UNAUTHORIZED,
};
use otti_test_support::constant::{
    FAKE_SERVER_BIND_ADDRESS, HTTP_SCHEME_PREFIX, HTTP_STATUS_SERVICE_UNAVAILABLE,
    NOT_A_PROBLEM_LARGE_TEXT, PROBLEM_INTERNAL_JSON, PROBLEM_UNAUTHORIZED_JSON,
    SYNTHETIC_SERVER_URL, TEST_URL_PASSWORD, TEST_URL_USERNAME, URL_USERINFO_SEPARATOR,
};
use url::Url;

#[test]
fn unauthorized_problem_is_classified_as_auth_error() {
    match classify_http_error(HTTP_STATUS_UNAUTHORIZED, PROBLEM_UNAUTHORIZED_JSON) {
        ApiError::Auth(problem) => {
            assert_eq!(problem.status, HTTP_STATUS_UNAUTHORIZED);
            assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
        }
        other => panic!("expected auth error, got {other:?}"),
    }
}

#[test]
fn server_error_is_classified_as_transient() {
    let error = classify_http_error(HTTP_STATUS_SERVICE_UNAVAILABLE, PROBLEM_INTERNAL_JSON);
    assert!(matches!(error, ApiError::Transient(_)));
    let problem: Problem = serde_json::from_str(PROBLEM_INTERNAL_JSON).expect("problem fixture");
    assert_eq!(problem.code, PROBLEM_CODE_INTERNAL);
}

#[test]
fn non_problem_body_is_truncated_to_the_fallback_detail_limit() {
    match classify_http_error(HTTP_STATUS_BAD_REQUEST, NOT_A_PROBLEM_LARGE_TEXT) {
        ApiError::Rejected(problem) => {
            assert_eq!(problem.status, HTTP_STATUS_BAD_REQUEST);
            assert_eq!(problem.title, FALLBACK_PROBLEM_TITLE);
            assert_eq!(
                problem.detail.chars().count(),
                FALLBACK_PROBLEM_DETAIL_MAX_LENGTH
            );
            assert!(NOT_A_PROBLEM_LARGE_TEXT.trim().starts_with(&problem.detail));
        }
        other => panic!("expected rejected error, got {other:?}"),
    }
}

#[test]
fn agent_api_client_constructs_for_server_url() {
    let server_url = Url::parse(SYNTHETIC_SERVER_URL).expect("server URL");
    AgentApiClient::new(server_url).expect("build API client");
}

#[test]
fn agent_api_client_connection_error_redacts_url_credentials() {
    let listener = TcpListener::bind(FAKE_SERVER_BIND_ADDRESS).expect("bind unused port");
    let address = listener.local_addr().expect("unused port address");
    drop(listener);
    let address_text = address.to_string();
    let mut server_url =
        Url::parse(&[HTTP_SCHEME_PREFIX, address_text.as_str()].concat()).expect("server URL");
    server_url
        .set_username(TEST_URL_USERNAME)
        .expect("set username");
    server_url
        .set_password(Some(TEST_URL_PASSWORD))
        .expect("set password");
    let client = AgentApiClient::new(server_url).expect("build API client");
    let request: JoinRequest =
        serde_json::from_str(JOIN_REQUEST_JSON).expect("join request fixture");
    let error = client
        .exchange_join_token(TEST_JOIN_TOKEN, &request)
        .expect_err("connection failure");
    let ApiError::Transient(message) = error else {
        panic!("expected transient error");
    };
    assert!(!message.contains(TEST_URL_USERNAME));
    assert!(!message.contains(TEST_URL_PASSWORD));
    assert!(!message.contains(URL_USERINFO_SEPARATOR));
}

#[test]
fn api_timeouts_match_client_budget() {
    assert_eq!(API_CONNECT_TIMEOUT_SECONDS, 5);
    assert_eq!(API_READ_TIMEOUT_SECONDS, 8);
    assert_eq!(API_GLOBAL_TIMEOUT_SECONDS, 10);
}

//! API client error classification and construction.

mod common;

use common::constant::*;
use otti_agent::api::{AgentApiClient, ApiError, classify_http_error};
use otti_api::constant::{PROBLEM_CODE_INTERNAL, PROBLEM_CODE_UNAUTHORIZED};
use otti_shared::constant::{
    API_CONNECT_TIMEOUT_SECONDS, API_GLOBAL_TIMEOUT_SECONDS, API_READ_TIMEOUT_SECONDS,
    HTTP_STATUS_UNAUTHORIZED,
};
use otti_test_support::constant::SYNTHETIC_SERVER_URL;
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
    let problem: otti_api::Problem =
        serde_json::from_str(PROBLEM_INTERNAL_JSON).expect("problem fixture");
    assert_eq!(problem.code, PROBLEM_CODE_INTERNAL);
}

#[test]
fn agent_api_client_constructs_for_server_url() {
    let server_url = Url::parse(SYNTHETIC_SERVER_URL).expect("server URL");
    AgentApiClient::new(server_url).expect("build API client");
}

#[test]
fn api_timeouts_match_client_budget() {
    assert_eq!(API_CONNECT_TIMEOUT_SECONDS, 5);
    assert_eq!(API_READ_TIMEOUT_SECONDS, 8);
    assert_eq!(API_GLOBAL_TIMEOUT_SECONDS, 10);
}

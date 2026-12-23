//! Join enrollment and collect token storage against a scripted HTTP server.

mod common;

use common::constant::*;
use otti_agent::AgentError;
use otti_agent::api::{AgentApiClient, ApiError};
use otti_agent::constant::AUTHORIZATION_HEADER_NAME;
use otti_agent::state::{AgentState, ensure_collect_token};
use otti_api::JoinRequest;
use otti_api::constant::{
    AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_SEPARATOR, JOIN_PATH,
    PROBLEM_CODE_UNAUTHORIZED,
};
use otti_test_support::ScriptedHttpServer;
use otti_test_support::constant::{HTTP_HEADER_NAME_VALUE_SEPARATOR, HTTP_HEADER_TERMINATOR};

fn build_state(directory: &tempfile::TempDir) -> AgentState {
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    AgentState::open(&state_dir).expect("open state")
}

#[test]
fn join_exchange_against_scripted_fake_server_stores_token() {
    let server = ScriptedHttpServer::start(vec![HTTP_JOIN_OK_RESPONSE.to_vec()]);
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let client = AgentApiClient::new(server.get_url()).expect("build client");
    let token = ensure_collect_token(&state, TEST_REPORTER_ID, Some(TEST_JOIN_TOKEN), &client)
        .expect("join exchange");
    assert_eq!(token, TEST_COLLECT_TOKEN);
    assert_eq!(
        state.load_collect_token().expect("load stored token"),
        Some(TEST_COLLECT_TOKEN.to_owned())
    );

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert!(request.contains(JOIN_PATH));
    let expected_authorization = [
        AUTHORIZATION_HEADER_NAME,
        HTTP_HEADER_NAME_VALUE_SEPARATOR,
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        TEST_JOIN_TOKEN,
    ]
    .concat();
    assert!(request.contains(&expected_authorization));
    let terminator =
        std::str::from_utf8(HTTP_HEADER_TERMINATOR).expect("header terminator is UTF-8");
    let body = request
        .split_once(terminator)
        .map(|(_, body)| body)
        .expect("request has body");
    let actual_request: JoinRequest = serde_json::from_str(body).expect("join request JSON");
    let expected_request: JoinRequest =
        serde_json::from_str(JOIN_REQUEST_JSON).expect("join request fixture");
    assert_eq!(actual_request, expected_request);
}

#[test]
fn missing_collect_token_and_join_token_is_an_error() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let api = common::fake_api::FakeAgentApi::new();
    let error =
        ensure_collect_token(&state, TEST_REPORTER_ID, None, &api).expect_err("missing join token");
    assert!(matches!(error, AgentError::MissingCollectToken(_)));
}

#[test]
fn join_reporter_mismatch_is_rejected() {
    let server = ScriptedHttpServer::start(vec![HTTP_JOIN_MISMATCH_RESPONSE.to_vec()]);
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let client = AgentApiClient::new(server.get_url()).expect("build client");
    let error = ensure_collect_token(&state, TEST_REPORTER_ID, Some(TEST_JOIN_TOKEN), &client)
        .expect_err("mismatched reporter");
    assert!(matches!(
        error,
        AgentError::ReporterIdMismatch { expected, got }
            if expected == TEST_REPORTER_ID && got == MISMATCH_REPORTER_ID
    ));
    assert_eq!(state.load_collect_token().expect("load token"), None);
}

#[test]
fn auth_rejection_from_join_is_fatal() {
    let server = ScriptedHttpServer::start(vec![HTTP_UNAUTHORIZED_RESPONSE.to_vec()]);
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let client = AgentApiClient::new(server.get_url()).expect("build client");
    let error = ensure_collect_token(&state, TEST_REPORTER_ID, Some(TEST_JOIN_TOKEN), &client)
        .expect_err("unauthorized join");
    match error {
        AgentError::Api(ApiError::Auth(problem)) => {
            assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
        }
        other => panic!("expected auth error, got {other:?}"),
    }
}

//! API client join exchange and report upload requests.

mod common;

use common::constant::*;
use otti_api::constant::{
    AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_SEPARATOR, JOIN_PATH, REPORTS_PATH,
};
use otti_api::{JoinRequest, JoinResponse, Report};
use otti_cli::api::ApiClient;
use otti_cli::constant::AUTHORIZATION_HEADER_NAME;
use otti_test_support::ScriptedHttpServer;
use otti_test_support::constant::HTTP_HEADER_NAME_VALUE_SEPARATOR;
use otti_test_support::constant::HTTP_HEADER_TERMINATOR;

fn get_request_body(request: &str) -> &str {
    let terminator =
        std::str::from_utf8(HTTP_HEADER_TERMINATOR).expect("header terminator is UTF-8");
    request
        .split_once(terminator)
        .map(|(_, body)| body)
        .expect("request has body")
}

fn build_expected_authorization(token: &str) -> String {
    [
        AUTHORIZATION_HEADER_NAME,
        HTTP_HEADER_NAME_VALUE_SEPARATOR,
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        token,
    ]
    .concat()
}

#[test]
fn api_client_exchange_join_token_posts_request() {
    let server = ScriptedHttpServer::start(vec![HTTP_JOIN_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let expected_reporter =
        otti_api::derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let request = JoinRequest {
        identity_hash: expected_reporter,
    };
    let response = client
        .exchange_join_token(TEST_JOIN_TOKEN, &request)
        .expect("exchange join token");
    let expected: JoinResponse =
        serde_json::from_str(JOIN_RESPONSE_JSON).expect("join response fixture");
    assert_eq!(response, expected);
    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let raw_request = &requests[0];
    assert!(raw_request.starts_with(HTTP_POST_METHOD_PREFIX));
    assert!(raw_request.contains(JOIN_PATH));
    assert!(raw_request.contains(&build_expected_authorization(TEST_JOIN_TOKEN)));
    let actual_request: JoinRequest =
        serde_json::from_str(get_request_body(raw_request)).expect("join request JSON");
    assert_eq!(actual_request, request);
}

#[test]
fn api_client_put_report_posts_report() {
    let server = ScriptedHttpServer::start(vec![HTTP_REPORT_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let report: Report = serde_json::from_str(PROXY_REPORT_JSON).expect("proxy report fixture");
    client
        .put_report(TEST_COLLECT_TOKEN, &report)
        .expect("put report");
    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let raw_request = &requests[0];
    assert!(raw_request.starts_with(HTTP_POST_METHOD_PREFIX));
    assert!(raw_request.contains(REPORTS_PATH));
    assert!(raw_request.contains(&build_expected_authorization(TEST_COLLECT_TOKEN)));
    let actual_report: Report =
        serde_json::from_str(get_request_body(raw_request)).expect("report JSON");
    assert_eq!(actual_report, report);
}

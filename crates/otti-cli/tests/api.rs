//! API client and RFC 9457 problem classification.

mod common;

use common::constant::*;
use common::fake_server::ScriptedHttpServer;
use otti_api::constant::{
    AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_SEPARATOR, GRAPH_PATH, IMPACT_PATH,
    IMPACT_ROOT_PARAMETER, JOIN_TOKENS_PATH, NODES_PATH, NODES_QUERY_PARAMETER,
    PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND, PROBLEM_CODE_INTERNAL, PROBLEM_CODE_UNAUTHORIZED,
};
use otti_api::{Impact, JoinTokenCreateRequest, NodeLookup, Problem, TokenCreateResponse};
use otti_cli::api::{
    ApiClient, ApiError, ProblemClass, classify_http_error, classify_problem, parse_json_response,
    parse_problem,
};
use otti_cli::constant::{
    AUTHORIZATION_HEADER_NAME, FALLBACK_PROBLEM_CODE, FALLBACK_PROBLEM_TITLE,
    HTTP_STATUS_UNAUTHORIZED,
};

fn assert_bearer_authorization(request: &str) {
    let expected = [
        AUTHORIZATION_HEADER_NAME,
        HTTP_HEADER_NAME_VALUE_SEPARATOR,
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        TEST_ADMIN_TOKEN,
    ]
    .concat();
    assert!(
        request.contains(&expected),
        "request must carry bearer token"
    );
}

#[test]
fn parses_rfc9457_problem_body() {
    let problem = parse_problem(PROBLEM_UNAUTHORIZED_JSON).expect("problem body");
    assert_eq!(problem.status, HTTP_STATUS_UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
}

#[test]
fn rejects_non_problem_body() {
    assert!(parse_problem(NOT_A_PROBLEM_TEXT).is_none());
}

#[test]
fn parse_json_response_decodes_node_lookup() {
    let lookup: NodeLookup = parse_json_response(NODE_LOOKUP_JSON).expect("node lookup");
    let expected: NodeLookup = serde_json::from_str(NODE_LOOKUP_JSON).expect("node lookup fixture");
    assert_eq!(lookup, expected);
}

#[test]
fn unauthorized_problem_classifies_as_authentication() {
    let problem: Problem =
        serde_json::from_str(PROBLEM_UNAUTHORIZED_JSON).expect("problem fixture");
    assert_eq!(classify_problem(&problem), ProblemClass::Authentication);
}

#[test]
fn impact_not_found_problem_classifies_as_domain() {
    let problem: Problem =
        serde_json::from_str(PROBLEM_IMPACT_NOT_FOUND_JSON).expect("problem fixture");
    assert_eq!(problem.code, PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND);
    assert_eq!(classify_problem(&problem), ProblemClass::Domain);
}

#[test]
fn impact_ambiguous_problem_classifies_as_domain() {
    let problem: Problem =
        serde_json::from_str(PROBLEM_IMPACT_AMBIGUOUS_JSON).expect("problem fixture");
    assert_eq!(
        problem.candidates,
        vec![TEST_CANDIDATE_ONE.to_owned(), TEST_CANDIDATE_TWO.to_owned()]
    );
    assert_eq!(classify_problem(&problem), ProblemClass::Domain);
}

#[test]
fn internal_problem_classifies_as_server() {
    let problem: Problem = serde_json::from_str(PROBLEM_INTERNAL_JSON).expect("problem fixture");
    assert_eq!(problem.code, PROBLEM_CODE_INTERNAL);
    assert_eq!(classify_problem(&problem), ProblemClass::Server);
}

#[test]
fn classify_http_error_parses_problem() {
    match classify_http_error(HTTP_STATUS_UNAUTHORIZED, PROBLEM_UNAUTHORIZED_JSON) {
        ApiError::Problem(problem) => {
            assert_eq!(problem.status, HTTP_STATUS_UNAUTHORIZED);
            assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
        }
        other => panic!("expected problem error, got {other:?}"),
    }
}

#[test]
fn classify_http_error_uses_fallback_for_non_problem_body() {
    match classify_http_error(HTTP_STATUS_SERVICE_UNAVAILABLE, NOT_A_PROBLEM_TEXT) {
        ApiError::Problem(problem) => {
            assert_eq!(problem.status, HTTP_STATUS_SERVICE_UNAVAILABLE);
            assert_eq!(problem.title, FALLBACK_PROBLEM_TITLE);
            assert_eq!(problem.code, FALLBACK_PROBLEM_CODE);
            assert_eq!(problem.detail, NOT_A_PROBLEM_TEXT.trim());
        }
        other => panic!("expected fallback problem, got {other:?}"),
    }
}

#[test]
fn api_client_get_graph_returns_json() {
    let server = ScriptedHttpServer::start(vec![HTTP_GRAPH_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url()).expect("build client");
    let graph = client.get_graph(TEST_ADMIN_TOKEN).expect("get graph");
    let expected: serde_json::Value = serde_json::from_str(GRAPH_JSON).expect("graph fixture");
    assert_eq!(graph, expected);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert!(request.starts_with(HTTP_GET_METHOD_PREFIX));
    assert!(request.contains(GRAPH_PATH));
    assert_bearer_authorization(request);
}

#[test]
fn api_client_lookup_nodes_sends_query_and_parses() {
    let server = ScriptedHttpServer::start(vec![HTTP_NODE_LOOKUP_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url()).expect("build client");
    let lookup = client
        .lookup_nodes(TEST_ADMIN_TOKEN, TEST_QUERY)
        .expect("lookup nodes");
    let expected: NodeLookup = serde_json::from_str(NODE_LOOKUP_JSON).expect("node lookup fixture");
    assert_eq!(lookup, expected);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert!(request.starts_with(HTTP_GET_METHOD_PREFIX));
    assert!(request.contains(NODES_PATH));
    assert!(request.contains(NODES_QUERY_PARAMETER));
    assert!(request.contains(TEST_QUERY));
    assert_bearer_authorization(request);
}

#[test]
fn api_client_compute_impact_sends_root_and_parses() {
    let server = ScriptedHttpServer::start(vec![HTTP_IMPACT_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url()).expect("build client");
    let impact = client
        .compute_impact(TEST_ADMIN_TOKEN, TEST_ROOT)
        .expect("compute impact");
    let expected: Impact = serde_json::from_str(IMPACT_JSON).expect("impact fixture");
    assert_eq!(impact, expected);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert!(request.starts_with(HTTP_GET_METHOD_PREFIX));
    assert!(request.contains(IMPACT_PATH));
    assert!(request.contains(IMPACT_ROOT_PARAMETER));
    assert!(request.contains(ENCODED_ROOT_VALUE));
    assert_bearer_authorization(request);
}

#[test]
fn api_client_create_join_token_posts_request() {
    let server = ScriptedHttpServer::start(vec![HTTP_JOIN_TOKEN_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url()).expect("build client");
    let request = JoinTokenCreateRequest {
        ttl_seconds: Some(TEST_TTL_SECONDS),
    };
    let response = client
        .create_join_token(TEST_ADMIN_TOKEN, &request)
        .expect("create join token");
    let expected: TokenCreateResponse =
        serde_json::from_str(JOIN_TOKEN_RESPONSE_JSON).expect("join token fixture");
    assert_eq!(response, expected);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let raw_request = &requests[0];
    assert!(raw_request.starts_with(HTTP_POST_METHOD_PREFIX));
    assert!(raw_request.contains(JOIN_TOKENS_PATH));
    assert_bearer_authorization(raw_request);
    let terminator =
        std::str::from_utf8(HTTP_HEADER_TERMINATOR).expect("header terminator is UTF-8");
    let body = raw_request
        .split_once(terminator)
        .map(|(_, body)| body)
        .expect("request has body");
    let actual_request: JoinTokenCreateRequest =
        serde_json::from_str(body).expect("join request JSON");
    assert_eq!(actual_request, request);
}

#[test]
fn api_client_lookup_nodes_percent_encodes_query() {
    let server = ScriptedHttpServer::start(vec![HTTP_NODE_LOOKUP_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url()).expect("build client");
    client
        .lookup_nodes(TEST_ADMIN_TOKEN, ENCODED_QUERY_VALUE)
        .expect("lookup nodes");

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(ENCODED_QUERY_VALUE_ENCODED));
}

#[test]
fn api_client_preserves_server_base_path() {
    let server = ScriptedHttpServer::start(vec![HTTP_GRAPH_OK_RESPONSE.to_vec()]);
    let mut server_url = server.get_url();
    server_url.set_path(TEST_SERVER_BASE_PATH);
    let client = ApiClient::new(server_url).expect("build client");
    client.get_graph(TEST_ADMIN_TOKEN).expect("get graph");

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(&[TEST_SERVER_BASE_PATH, GRAPH_PATH].concat()));
}

//! API client and RFC 9457 problem classification.

mod common;

use std::net::TcpListener;

use common::constant::*;
use otti_api::constant::{
    GRAPH_PATH, IMPACT_PATH, IMPACT_ROOT_PARAMETER, JOIN_TOKENS_PATH, META_PATH,
    METADATA_FILTER_PARAMETER_PREFIX, NODES_PATH, NODES_QUERY_PARAMETER,
    PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND, PROBLEM_CODE_INTERNAL, PROBLEM_CODE_UNAUTHORIZED,
};
use otti_api::{Impact, JoinTokenCreateRequest, Meta, NodeLookup, Problem, TokenCreateResponse};
use otti_cli::api::{
    ApiClient, ApiError, ProblemClass, classify_http_error, classify_problem, parse_json_response,
    parse_problem,
};
use otti_cli::constant::{
    AUTHORIZATION_HEADER_NAME, HTTP_STATUS_CONFLICT, HTTP_STATUS_NOT_FOUND, KEY_VALUE_SEPARATOR,
};
use otti_cli::metadata_filter::{build_metadata_query_parameters, parse_metadata_filters};
use otti_shared::constant::{
    FALLBACK_PROBLEM_CODE, FALLBACK_PROBLEM_DETAIL_MAX_LENGTH, FALLBACK_PROBLEM_TITLE,
    HTTP_STATUS_UNAUTHORIZED,
};
use otti_test_support::ScriptedHttpServer;
use otti_test_support::assert_bearer_authorization;
use otti_test_support::constant::{
    FAKE_SERVER_BIND_ADDRESS, HTTP_GET_METHOD_PREFIX, HTTP_HEADER_TERMINATOR,
    HTTP_META_OK_RESPONSE, HTTP_POST_METHOD_PREFIX, HTTP_REDIRECT_LOCATION_PLACEHOLDER,
    HTTP_REDIRECT_RESPONSE_TEMPLATE, HTTP_SCHEME_PREFIX, HTTP_STATUS_INTERNAL_SERVER_ERROR,
    HTTP_STATUS_SERVICE_UNAVAILABLE, HTTP_STATUS_TEMPORARY_REDIRECT, META_JSON,
    NOT_A_PROBLEM_LARGE_TEXT, NOT_A_PROBLEM_TEXT, PROBLEM_INTERNAL_JSON, PROBLEM_UNAUTHORIZED_JSON,
    TEST_URL_PASSWORD, TEST_URL_USERNAME, URL_USERINFO_SEPARATOR,
};
use url::Url;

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
fn impact_not_found_problem_classifies_as_domain_only_at_not_found_status() {
    let mut problem: Problem =
        serde_json::from_str(PROBLEM_IMPACT_NOT_FOUND_JSON).expect("problem fixture");
    problem.status = HTTP_STATUS_NOT_FOUND;
    assert_eq!(classify_problem(&problem), ProblemClass::Domain);
    problem.status = HTTP_STATUS_CONFLICT;
    assert_eq!(classify_problem(&problem), ProblemClass::Usage);
    problem.status = HTTP_STATUS_INTERNAL_SERVER_ERROR;
    assert_eq!(classify_problem(&problem), ProblemClass::Server);
}

#[test]
fn impact_ambiguous_problem_classifies_as_domain_only_at_conflict_status() {
    let mut problem: Problem =
        serde_json::from_str(PROBLEM_IMPACT_AMBIGUOUS_JSON).expect("problem fixture");
    problem.status = HTTP_STATUS_CONFLICT;
    assert_eq!(classify_problem(&problem), ProblemClass::Domain);
    problem.status = HTTP_STATUS_NOT_FOUND;
    assert_eq!(classify_problem(&problem), ProblemClass::Usage);
    problem.status = HTTP_STATUS_INTERNAL_SERVER_ERROR;
    assert_eq!(classify_problem(&problem), ProblemClass::Server);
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
fn classify_http_error_truncates_large_non_problem_body() {
    match classify_http_error(HTTP_STATUS_SERVICE_UNAVAILABLE, NOT_A_PROBLEM_LARGE_TEXT) {
        ApiError::Problem(problem) => {
            assert_eq!(problem.detail.len(), FALLBACK_PROBLEM_DETAIL_MAX_LENGTH);
            assert!(NOT_A_PROBLEM_LARGE_TEXT.trim().starts_with(&problem.detail));
        }
        other => panic!("expected fallback problem, got {other:?}"),
    }
}

#[test]
fn classify_http_error_uses_actual_http_status() {
    match classify_http_error(HTTP_STATUS_INTERNAL_SERVER_ERROR, PROBLEM_UNAUTHORIZED_JSON) {
        ApiError::Problem(problem) => {
            assert_eq!(problem.status, HTTP_STATUS_INTERNAL_SERVER_ERROR);
            assert_eq!(classify_problem(&problem), ProblemClass::Server);
        }
        other => panic!("expected problem error, got {other:?}"),
    }
}

#[test]
fn api_client_get_meta_reads_without_authorization() {
    let server = ScriptedHttpServer::start(vec![HTTP_META_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let meta = client.get_meta().expect("get meta");
    let expected: Meta = serde_json::from_str(META_JSON).expect("meta fixture");
    assert_eq!(meta, expected);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert!(request.starts_with(HTTP_GET_METHOD_PREFIX));
    assert!(request.contains(META_PATH));
    assert!(!request.contains(AUTHORIZATION_HEADER_NAME));
}

#[test]
fn api_client_get_graph_returns_json() {
    let server = ScriptedHttpServer::start(vec![HTTP_GRAPH_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let graph = client.get_graph(TEST_ADMIN_TOKEN, &[]).expect("get graph");
    let expected: serde_json::Value = serde_json::from_str(GRAPH_JSON).expect("graph fixture");
    assert_eq!(graph, expected);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert!(request.starts_with(HTTP_GET_METHOD_PREFIX));
    assert!(request.contains(GRAPH_PATH));
    assert_bearer_authorization(request, TEST_ADMIN_TOKEN);
}

#[test]
fn api_client_lookup_nodes_sends_query_and_parses() {
    let server = ScriptedHttpServer::start(vec![HTTP_NODE_LOOKUP_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let lookup = client
        .lookup_nodes(TEST_ADMIN_TOKEN, Some(TEST_QUERY), &[])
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
    assert_bearer_authorization(request, TEST_ADMIN_TOKEN);
}

#[test]
fn api_client_compute_impact_sends_root_and_parses() {
    let server = ScriptedHttpServer::start(vec![HTTP_IMPACT_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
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
    assert_bearer_authorization(request, TEST_ADMIN_TOKEN);
}

#[test]
fn api_client_create_join_token_posts_request() {
    let server = ScriptedHttpServer::start(vec![HTTP_JOIN_TOKEN_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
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
    assert_bearer_authorization(raw_request, TEST_ADMIN_TOKEN);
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
    let client = ApiClient::new(server.get_url());
    client
        .lookup_nodes(TEST_ADMIN_TOKEN, Some(ENCODED_QUERY_VALUE), &[])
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
    let client = ApiClient::new(server_url);
    client.get_graph(TEST_ADMIN_TOKEN, &[]).expect("get graph");

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(&[TEST_SERVER_BASE_PATH, GRAPH_PATH].concat()));
}

#[test]
fn connection_error_redacts_url_credentials() {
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
    let client = ApiClient::new(server_url);
    let error = client
        .get_graph(TEST_ADMIN_TOKEN, &[])
        .expect_err("connection failure");
    let ApiError::Connection(message) = error else {
        panic!("expected connection error");
    };
    assert!(!message.contains(TEST_URL_USERNAME));
    assert!(!message.contains(TEST_URL_PASSWORD));
    assert!(!message.contains(URL_USERINFO_SEPARATOR));
}

#[test]
fn api_client_does_not_follow_redirects_or_forward_token() {
    let target_server = ScriptedHttpServer::start(vec![HTTP_GRAPH_OK_RESPONSE.to_vec()]);
    let target_url = target_server.get_url().to_string();
    let redirect_response = HTTP_REDIRECT_RESPONSE_TEMPLATE
        .replace(HTTP_REDIRECT_LOCATION_PLACEHOLDER, &target_url)
        .into_bytes();
    let redirect_server = ScriptedHttpServer::start(vec![redirect_response]);
    let client = ApiClient::new(redirect_server.get_url());
    let error = client
        .get_graph(TEST_ADMIN_TOKEN, &[])
        .expect_err("redirect not followed");
    match error {
        ApiError::Problem(problem) => assert_eq!(problem.status, HTTP_STATUS_TEMPORARY_REDIRECT),
        other => panic!("expected redirect problem, got {other:?}"),
    }
    let redirect_requests = redirect_server.get_requests();
    assert_eq!(redirect_requests.len(), 1);
    assert_bearer_authorization(&redirect_requests[0], TEST_ADMIN_TOKEN);
    assert!(target_server.get_requests().is_empty());
}

#[test]
fn api_client_lookup_nodes_encodes_query_and_filters() {
    let server = ScriptedHttpServer::start(vec![HTTP_NODE_LOOKUP_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let filters = parse_metadata_filters(&[TEST_METADATA_ARGUMENT.to_owned()]).expect("filters");
    let lookup = client
        .lookup_nodes(TEST_ADMIN_TOKEN, Some(TEST_QUERY), &filters)
        .expect("lookup nodes with metadata");
    let expected: NodeLookup = serde_json::from_str(NODE_LOOKUP_JSON).expect("node lookup fixture");
    assert_eq!(lookup, expected);
    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert!(request.starts_with(HTTP_GET_METHOD_PREFIX));
    assert!(request.contains(NODES_PATH));
    assert!(request.contains(&[NODES_QUERY_PARAMETER, KEY_VALUE_SEPARATOR, TEST_QUERY].concat()));
    assert!(request.contains(ENCODED_METADATA_FILTER));
    assert_bearer_authorization(request, TEST_ADMIN_TOKEN);
}

#[test]
fn api_client_lookup_nodes_allows_no_query_with_metadata_filters() {
    let server = ScriptedHttpServer::start(vec![HTTP_NODE_LOOKUP_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let filters = parse_metadata_filters(&[TEST_METADATA_ARGUMENT.to_owned()]).expect("filters");
    client
        .lookup_nodes(TEST_ADMIN_TOKEN, None, &filters)
        .expect("metadata-only lookup");
    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(NODES_PATH));
    assert!(!requests[0].contains(&[NODES_QUERY_PARAMETER, KEY_VALUE_SEPARATOR].concat()));
    assert!(requests[0].contains(ENCODED_METADATA_FILTER));
}

#[test]
fn api_client_get_graph_encodes_filters() {
    let server = ScriptedHttpServer::start(vec![HTTP_GRAPH_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let filters =
        parse_metadata_filters(&[TEST_GRAPH_METADATA_ARGUMENT.to_owned()]).expect("filters");
    let graph = client
        .get_graph(TEST_ADMIN_TOKEN, &filters)
        .expect("filtered graph");
    let expected: serde_json::Value = serde_json::from_str(GRAPH_JSON).expect("graph fixture");
    assert_eq!(graph, expected);
    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert!(request.starts_with(HTTP_GET_METHOD_PREFIX));
    assert!(request.contains(GRAPH_PATH));
    assert!(request.contains(ENCODED_GRAPH_METADATA_FILTER));
    assert_bearer_authorization(request, TEST_ADMIN_TOKEN);
}

#[test]
fn metadata_query_parameters_preserve_metadata_prefix_and_value() {
    let filters = parse_metadata_filters(&[TEST_METADATA_ARGUMENT.to_owned()]).expect("filters");
    assert_eq!(
        build_metadata_query_parameters(&filters),
        vec![(
            [METADATA_FILTER_PARAMETER_PREFIX, TEST_METADATA_KEY].concat(),
            TEST_METADATA_VALUE.to_owned()
        )]
    );
}

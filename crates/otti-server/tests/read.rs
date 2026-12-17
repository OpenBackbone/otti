//! Read endpoints: graph ETag, node lookup, impact, label check and scopes.

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::http::Method;
use axum::http::StatusCode;
use axum::http::header::{CONTENT_TYPE, ETAG, IF_NONE_MATCH, VARY};
use common::constant::*;
use common::{
    assert_response_header, build_matching_if_none_match_values, build_query_uri,
    build_store_with_reports, build_test_config, build_test_reporter_id,
    build_test_state_with_store, build_test_timestamp, create_test_token, parse_json_fixture,
    read_problem_response, read_response, send_api_request, send_api_request_with_header,
    send_api_request_with_headers,
};
use otti_api::constant::{
    NODE_KIND_MACHINE, PROBLEM_CODE_FORBIDDEN, PROBLEM_CODE_IMPACT_ROOT_AMBIGUOUS,
    PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND, PROBLEM_CODE_INVALID_REQUEST, PROBLEM_CODE_UNAUTHORIZED,
};
use otti_api::{
    EdgeKind, Graph, Impact, LabelCheckResponse, NodeLookup, NodeState, Severity, TokenScope,
};
use otti_core::constant::RULE_REF_DANGLING;
use otti_core::identifiers::build_node_id;
use otti_core::store::Store;
use otti_server::build_router;
use otti_server::constant::{
    CHECK_PATH, ENTITY_TAG_QUOTE, GRAPH_PATH, IF_NONE_MATCH_ANY, IMPACT_PATH,
    IMPACT_ROOT_PARAMETER, NODES_PATH, NODES_QUERY_PARAMETER, PROBLEM_DETAIL_INVALID_QUERY,
    REPORTS_PATH, VARY_AUTHORIZATION,
};
use otti_server::error::ServerError;
use otti_server::query::get_required_query_parameter;

fn build_read_router(reports: &[(&[u8], &str)]) -> (Arc<Store>, Router, String) {
    let store = build_store_with_reports(reports);
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let read_token = create_test_token(&store, TokenScope::Read, None, now);
    let state = build_test_state_with_store(
        store.clone(),
        build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)),
        FIXED_NOW_SECONDS,
    );
    (store, build_router(state), read_token)
}

fn build_router_from_store(store: Arc<Store>) -> Router {
    let state = build_test_state_with_store(
        store,
        build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)),
        FIXED_NOW_SECONDS,
    );
    build_router(state)
}

fn build_admin_router(reports: &[(&[u8], &str)]) -> (Router, String) {
    let store = build_store_with_reports(reports);
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let admin_token = create_test_token(&store, TokenScope::Admin, None, now);
    (build_router_from_store(store), admin_token)
}

async fn fetch_graph_etag(router: Router, read_token: &str) -> String {
    let response = send_api_request(router, Method::GET, GRAPH_PATH, Some(read_token), None).await;
    let (status, headers, _) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    headers
        .get(ETAG)
        .expect("graph response ETag")
        .to_str()
        .expect("text ETag")
        .to_owned()
}

#[tokio::test]
async fn graph_returns_revision_as_strong_etag() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    let response = send_api_request(router, Method::GET, GRAPH_PATH, Some(&read_token), None).await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_response_header(&headers, CONTENT_TYPE, JSON_CONTENT_TYPE);
    let graph: Graph = serde_json::from_slice(&body).expect("graph JSON");
    let expected_etag = format!("{ENTITY_TAG_QUOTE}{}{ENTITY_TAG_QUOTE}", graph.revision);
    assert_eq!(
        headers.get(ETAG).and_then(|value| value.to_str().ok()),
        Some(expected_etag.as_str())
    );
    assert_response_header(&headers, VARY, VARY_AUTHORIZATION);
    assert!(!graph.nodes.is_empty());
}

#[tokio::test]
async fn graph_if_none_match_matches_weakly_and_lists() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    let etag = fetch_graph_etag(router.clone(), &read_token).await;

    for if_none_match in build_matching_if_none_match_values(&etag) {
        let response = send_api_request_with_header(
            router.clone(),
            Method::GET,
            GRAPH_PATH,
            Some(&read_token),
            IF_NONE_MATCH,
            &if_none_match,
        )
        .await;
        let (status, headers, body) = read_response(response).await;
        assert_eq!(status, StatusCode::NOT_MODIFIED, "{if_none_match}");
        assert!(body.is_empty(), "{if_none_match}");
        assert_eq!(
            headers.get(ETAG).and_then(|value| value.to_str().ok()),
            Some(etag.as_str()),
            "{if_none_match}"
        );
        assert_response_header(&headers, VARY, VARY_AUTHORIZATION);
    }

    let response = send_api_request_with_header(
        router,
        Method::GET,
        GRAPH_PATH,
        Some(&read_token),
        IF_NONE_MATCH,
        UNRELATED_ENTITY_TAG,
    )
    .await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.is_empty());
    assert_eq!(
        headers.get(ETAG).and_then(|value| value.to_str().ok()),
        Some(etag.as_str())
    );
    assert_response_header(&headers, VARY, VARY_AUTHORIZATION);
}

#[tokio::test]
async fn if_none_match_edge_cases() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    let etag = fetch_graph_etag(router.clone(), &read_token).await;

    let response = send_api_request_with_header(
        router.clone(),
        Method::GET,
        GRAPH_PATH,
        Some(&read_token),
        IF_NONE_MATCH,
        IF_NONE_MATCH_ANY,
    )
    .await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert!(body.is_empty());
    assert_eq!(
        headers.get(ETAG).and_then(|value| value.to_str().ok()),
        Some(etag.as_str())
    );

    let response = send_api_request_with_header(
        router.clone(),
        Method::GET,
        GRAPH_PATH,
        Some(&read_token),
        IF_NONE_MATCH,
        IF_NONE_MATCH_NON_MATCHING_LIST,
    )
    .await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.is_empty());
    assert_eq!(
        headers.get(ETAG).and_then(|value| value.to_str().ok()),
        Some(etag.as_str())
    );

    let bare_revision = etag.trim_matches(ENTITY_TAG_QUOTE);
    let response = send_api_request_with_header(
        router.clone(),
        Method::GET,
        GRAPH_PATH,
        Some(&read_token),
        IF_NONE_MATCH,
        bare_revision,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.is_empty());

    let header_lines = [
        (IF_NONE_MATCH, UNRELATED_ENTITY_TAG),
        (IF_NONE_MATCH, etag.as_str()),
    ];
    let response = send_api_request_with_headers(
        router.clone(),
        Method::GET,
        GRAPH_PATH,
        Some(&read_token),
        &header_lines,
    )
    .await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert!(body.is_empty());
    assert_eq!(
        headers.get(ETAG).and_then(|value| value.to_str().ok()),
        Some(etag.as_str())
    );
    assert_response_header(&headers, VARY, VARY_AUTHORIZATION);
}

#[tokio::test]
async fn nodes_and_impact_emit_graph_etag_and_not_modified() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    let etag = fetch_graph_etag(router.clone(), &read_token).await;
    let nodes_uri = build_query_uri(NODES_PATH, NODES_QUERY_PARAMETER, TEST_REPORT_HOST_NAME);
    let impact_uri = build_query_uri(
        IMPACT_PATH,
        IMPACT_ROOT_PARAMETER,
        HOST_A_CHILD_DB_PUBLIC_ID,
    );

    for uri in [nodes_uri, impact_uri] {
        let response =
            send_api_request(router.clone(), Method::GET, &uri, Some(&read_token), None).await;
        let (status, headers, body) = read_response(response).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert_eq!(
            headers.get(ETAG).and_then(|value| value.to_str().ok()),
            Some(etag.as_str()),
            "{uri}"
        );
        assert_response_header(&headers, VARY, VARY_AUTHORIZATION);
        assert!(!body.is_empty(), "{uri}");

        let response = send_api_request_with_header(
            router.clone(),
            Method::GET,
            &uri,
            Some(&read_token),
            IF_NONE_MATCH,
            &etag,
        )
        .await;
        let (status, headers, body) = read_response(response).await;
        assert_eq!(status, StatusCode::NOT_MODIFIED, "{uri}");
        assert!(body.is_empty(), "{uri}");
        assert_eq!(
            headers.get(ETAG).and_then(|value| value.to_str().ok()),
            Some(etag.as_str()),
            "{uri}"
        );
        assert_response_header(&headers, VARY, VARY_AUTHORIZATION);
    }
}

#[tokio::test]
async fn nodes_lookup_matches_exact_public_id_and_empty_result() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    let exact_uri = build_query_uri(NODES_PATH, NODES_QUERY_PARAMETER, TEST_REPORT_HOST_NAME);
    let response = send_api_request(
        router.clone(),
        Method::GET,
        &exact_uri,
        Some(&read_token),
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let lookup: NodeLookup = serde_json::from_slice(&body).expect("node lookup JSON");
    assert_eq!(lookup.nodes.len(), 1);
    let host_node = &lookup.nodes[0];
    assert_eq!(host_node.public_id, TEST_REPORT_HOST_NAME);
    assert_eq!(host_node.kind, NODE_KIND_MACHINE);
    assert_eq!(host_node.state, NodeState::Unknown);
    assert_eq!(
        host_node.id,
        build_node_id(&build_test_reporter_id(TEST_MACHINE_ID), None)
    );

    let missing_uri = build_query_uri(NODES_PATH, NODES_QUERY_PARAMETER, MISSING_NODE_QUERY);
    let response =
        send_api_request(router, Method::GET, &missing_uri, Some(&read_token), None).await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let lookup: NodeLookup = serde_json::from_slice(&body).expect("empty lookup JSON");
    assert!(lookup.nodes.is_empty());
}

#[tokio::test]
async fn nodes_lookup_sorts_multiple_matches() {
    let (_store, router, read_token) = build_read_router(&DUPLICATE_REPORT_FIXTURES);
    let uri = build_query_uri(NODES_PATH, NODES_QUERY_PARAMETER, HOST_DUP_PUBLIC_ID);
    let response = send_api_request(router, Method::GET, &uri, Some(&read_token), None).await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let lookup: NodeLookup = serde_json::from_slice(&body).expect("node lookup JSON");
    assert_eq!(lookup.nodes.len(), 2);
    assert!(
        lookup
            .nodes
            .iter()
            .all(|node| node.public_id == HOST_DUP_PUBLIC_ID)
    );
    let ids: Vec<_> = lookup.nodes.iter().map(|node| node.id.clone()).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);
}

#[tokio::test]
async fn nodes_lookup_matches_merged_alias() {
    let store = build_store_with_reports(&READ_REPORT_FIXTURES);
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let host_reporter = build_test_reporter_id(TEST_MACHINE_ID);
    let subject_reporter = build_test_reporter_id(TEST_SUBJECT_MACHINE_ID);
    store
        .link(&subject_reporter, &host_reporter, HOST_A_CHILD_VM_KEY, now)
        .expect("store identity link");
    let read_token = create_test_token(&store, TokenScope::Read, None, now);
    let router = build_router_from_store(store);

    let alias_uri = build_query_uri(NODES_PATH, NODES_QUERY_PARAMETER, HOST_A_CHILD_VM_PUBLIC_ID);
    let response = send_api_request(router, Method::GET, &alias_uri, Some(&read_token), None).await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let lookup: NodeLookup = serde_json::from_slice(&body).expect("alias lookup JSON");
    assert_eq!(lookup.nodes.len(), 1);
    let merged = &lookup.nodes[0];
    assert_eq!(merged.public_id, VM_A1_PUBLIC_ID);
    assert_eq!(merged.aliases, vec![HOST_A_CHILD_VM_PUBLIC_ID.to_owned()]);
    assert_eq!(merged.id, build_node_id(&subject_reporter, None));
}

#[tokio::test]
async fn impact_returns_affected_nodes() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    let uri = build_query_uri(
        IMPACT_PATH,
        IMPACT_ROOT_PARAMETER,
        HOST_A_CHILD_DB_PUBLIC_ID,
    );
    let response = send_api_request(router, Method::GET, &uri, Some(&read_token), None).await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let impact: Impact = serde_json::from_slice(&body).expect("impact JSON");
    let reporter = build_test_reporter_id(TEST_MACHINE_ID);
    let web_id = build_node_id(&reporter, Some(HOST_A_CHILD_WEB_KEY));
    assert_eq!(impact.entries.len(), 1);
    assert_eq!(impact.entries[0].node, web_id);
    assert_eq!(impact.entries[0].path.len(), 1);
    assert_eq!(impact.entries[0].path[0].edge, EdgeKind::DependsOn);
    assert_eq!(impact.entries[0].path[0].node, web_id);
}

#[tokio::test]
async fn impact_not_found_returns_problem() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    let uri = build_query_uri(IMPACT_PATH, IMPACT_ROOT_PARAMETER, MISSING_NODE_QUERY);
    let response = send_api_request(router, Method::GET, &uri, Some(&read_token), None).await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(problem.code, PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND);
    assert!(problem.candidates.is_empty());
}

#[tokio::test]
async fn impact_ambiguous_returns_conflict_with_candidates() {
    let (_store, router, read_token) = build_read_router(&DUPLICATE_REPORT_FIXTURES);
    let uri = build_query_uri(IMPACT_PATH, IMPACT_ROOT_PARAMETER, HOST_DUP_PUBLIC_ID);
    let response = send_api_request(router, Method::GET, &uri, Some(&read_token), None).await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(problem.code, PROBLEM_CODE_IMPACT_ROOT_AMBIGUOUS);
    let mut expected = vec![
        build_test_reporter_id(TEST_MACHINE_ID).0,
        build_test_reporter_id(TEST_OTHER_MACHINE_ID).0,
    ];
    expected.sort();
    assert_eq!(problem.candidates, expected);
}

#[tokio::test]
async fn check_labels_reports_dangling_and_clean_violations() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    let response = send_api_request(
        router.clone(),
        Method::POST,
        CHECK_PATH,
        Some(&read_token),
        Some(parse_json_fixture(LABEL_CHECK_DANGLING_JSON)),
    )
    .await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_response_header(&headers, CONTENT_TYPE, JSON_CONTENT_TYPE);
    let checked: LabelCheckResponse = serde_json::from_slice(&body).expect("label check JSON");
    assert_eq!(checked.violations.len(), 1);
    let violation = &checked.violations[0];
    assert_eq!(violation.rule, RULE_REF_DANGLING);
    assert_eq!(violation.severity, Severity::Error);
    assert_eq!(violation.node, None);
    assert_eq!(violation.key.as_deref(), Some(DEPENDS_ON_LABEL_KEY));
    assert_eq!(violation.value.as_deref(), Some(DANGLING_REFERENCE));
    assert!(violation.candidates.is_empty());

    let response = send_api_request(
        router,
        Method::POST,
        CHECK_PATH,
        Some(&read_token),
        Some(parse_json_fixture(LABEL_CHECK_CLEAN_JSON)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let clean: LabelCheckResponse = serde_json::from_slice(&body).expect("clean label check JSON");
    assert!(clean.violations.is_empty());
}

#[tokio::test]
async fn missing_query_parameter_is_invalid_request() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    for path in [NODES_PATH, IMPACT_PATH] {
        let response =
            send_api_request(router.clone(), Method::GET, path, Some(&read_token), None).await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
    }
}

#[tokio::test]
async fn read_endpoints_require_read_scope() {
    let store = build_store_with_reports(&READ_REPORT_FIXTURES);
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let collect_token = create_test_token(
        &store,
        TokenScope::Collect,
        Some(build_test_reporter_id(TEST_MACHINE_ID)),
        now,
    );
    let write_token = create_test_token(&store, TokenScope::Write, None, now);
    let router = build_router_from_store(store);

    let response = send_api_request(router.clone(), Method::GET, GRAPH_PATH, None, None).await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);

    let response = send_api_request(
        router.clone(),
        Method::GET,
        GRAPH_PATH,
        Some(&collect_token),
        None,
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(problem.code, PROBLEM_CODE_FORBIDDEN);

    let response = send_api_request(
        router,
        Method::POST,
        CHECK_PATH,
        Some(&write_token),
        Some(parse_json_fixture(LABEL_CHECK_CLEAN_JSON)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let clean: LabelCheckResponse = serde_json::from_slice(&body).expect("clean label check JSON");
    assert!(clean.violations.is_empty());
}

#[test]
fn query_parameter_decoding_table() {
    for (raw_query, expected) in QUERY_DECODING_TABLE {
        let decoded = get_required_query_parameter(Some(raw_query), NODES_QUERY_PARAMETER)
            .expect("valid query");
        assert_eq!(decoded, expected, "{raw_query}");
    }
}

#[test]
fn query_parameter_rejects_malformed_escapes_and_duplicates() {
    for raw_query in QUERY_INVALID_INPUTS {
        let error = get_required_query_parameter(Some(raw_query), NODES_QUERY_PARAMETER)
            .expect_err("invalid query");
        assert!(
            matches!(
                error,
                ServerError::InvalidRequest(detail) if detail == PROBLEM_DETAIL_INVALID_QUERY
            ),
            "{raw_query}"
        );
    }
}

#[tokio::test]
async fn empty_query_parameters_are_invalid_request() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    let uris = [
        build_query_uri(NODES_PATH, NODES_QUERY_PARAMETER, EMPTY_VALUE),
        build_query_uri(IMPACT_PATH, IMPACT_ROOT_PARAMETER, EMPTY_VALUE),
    ];
    for uri in uris {
        let response =
            send_api_request(router.clone(), Method::GET, &uri, Some(&read_token), None).await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST, "{uri}");
    }
}

#[tokio::test]
async fn duplicate_query_parameters_are_invalid_request() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    for (path, raw_query) in [
        (NODES_PATH, QUERY_DUPLICATE_QUERY_RAW),
        (IMPACT_PATH, QUERY_DUPLICATE_ROOT_RAW),
    ] {
        let uri = format!("{path}{QUERY_STRING_SEPARATOR}{raw_query}");
        let response =
            send_api_request(router.clone(), Method::GET, &uri, Some(&read_token), None).await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST, "{uri}");
    }
}

#[tokio::test]
async fn label_check_unknown_field_is_invalid_request() {
    let (_store, router, read_token) = build_read_router(&READ_REPORT_FIXTURES);
    let response = send_api_request(
        router,
        Method::POST,
        CHECK_PATH,
        Some(&read_token),
        Some(parse_json_fixture(LABEL_CHECK_UNKNOWN_FIELD_JSON)),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
}

#[tokio::test]
async fn admin_token_can_read_graph() {
    let (router, admin_token) = build_admin_router(&READ_REPORT_FIXTURES);
    let response =
        send_api_request(router, Method::GET, GRAPH_PATH, Some(&admin_token), None).await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let graph: Graph = serde_json::from_slice(&body).expect("graph JSON");
    assert!(!graph.nodes.is_empty());
}

#[tokio::test]
async fn admin_token_can_lookup_nodes() {
    let (router, admin_token) = build_admin_router(&READ_REPORT_FIXTURES);
    let uri = build_query_uri(NODES_PATH, NODES_QUERY_PARAMETER, TEST_REPORT_HOST_NAME);
    let response = send_api_request(router, Method::GET, &uri, Some(&admin_token), None).await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let lookup: NodeLookup = serde_json::from_slice(&body).expect("node lookup JSON");
    assert_eq!(lookup.nodes.len(), 1);
}

#[tokio::test]
async fn admin_token_can_read_impact() {
    let (router, admin_token) = build_admin_router(&READ_REPORT_FIXTURES);
    let uri = build_query_uri(
        IMPACT_PATH,
        IMPACT_ROOT_PARAMETER,
        HOST_A_CHILD_DB_PUBLIC_ID,
    );
    let response = send_api_request(router, Method::GET, &uri, Some(&admin_token), None).await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let impact: Impact = serde_json::from_slice(&body).expect("impact JSON");
    assert_eq!(impact.entries.len(), 1);
}

#[tokio::test]
async fn admin_token_can_check_labels() {
    let (router, admin_token) = build_admin_router(&READ_REPORT_FIXTURES);
    let response = send_api_request(
        router,
        Method::POST,
        CHECK_PATH,
        Some(&admin_token),
        Some(parse_json_fixture(LABEL_CHECK_CLEAN_JSON)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let checked: LabelCheckResponse = serde_json::from_slice(&body).expect("label check JSON");
    assert!(checked.violations.is_empty());
}

#[tokio::test]
async fn admin_token_is_forbidden_on_report_ingestion() {
    let (router, admin_token) = build_admin_router(&READ_REPORT_FIXTURES);
    let response = send_api_request(
        router,
        Method::POST,
        REPORTS_PATH,
        Some(&admin_token),
        Some(parse_json_fixture(REPORT_JSON)),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(problem.code, PROBLEM_CODE_FORBIDDEN);
}

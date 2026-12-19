//! Metadata filter parsing and read endpoint filtering.

mod common;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::http::Method;
use axum::http::StatusCode;
use axum::http::header::{ETAG, IF_NONE_MATCH};
use common::constant::*;
use common::{
    build_query_uri, build_store_with_reports, build_test_config, build_test_state_with_store,
    build_test_timestamp, create_test_token, read_problem_response, read_response,
    send_api_request, send_api_request_with_header,
};
use otti_api::constant::{NODE_KIND_MACHINE, PROBLEM_CODE_INVALID_REQUEST};
use otti_api::{
    Edge, EdgeKind, Graph, Node, NodeId, NodeLookup, NodeState, Severity, TokenScope, Violation,
};
use otti_core::constant::RULE_LABEL_UNKNOWN_KEY;
use otti_core::store::Store;
use otti_server::constant::{
    GRAPH_PATH, NODES_PATH, NODES_QUERY_PARAMETER, PROBLEM_DETAIL_DUPLICATE_METADATA_FILTER,
    PROBLEM_DETAIL_INVALID_METADATA_FILTER, PROBLEM_DETAIL_METADATA_FILTER_EMPTY,
    QUERY_KEY_VALUE_SEPARATOR, QUERY_PARAMETER_SEPARATOR,
};
use otti_server::{build_router, filter_graph, parse_metadata_filters};
use serde_json::Value;

fn build_metadata_router() -> (Arc<Store>, Router, String) {
    let store = build_store_with_reports(&METADATA_REPORT_FIXTURES);
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let read_token = create_test_token(&store, TokenScope::Read, None, now);
    let state = build_test_state_with_store(
        store.clone(),
        build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)),
        FIXED_NOW_SECONDS,
    );
    (store, build_router(state), read_token)
}

fn build_raw_query_uri(path: &str, raw_query: &str) -> String {
    format!("{path}{QUERY_STRING_SEPARATOR}{raw_query}")
}

fn build_query_parameter(parameter: &str, value: &str) -> String {
    format!("{parameter}{QUERY_KEY_VALUE_SEPARATOR}{value}")
}

fn build_raw_query(parameters: &[(&str, &str)]) -> String {
    parameters
        .iter()
        .map(|(parameter, value)| build_query_parameter(parameter, value))
        .collect::<Vec<_>>()
        .join(&QUERY_PARAMETER_SEPARATOR.to_string())
}

fn build_node(public_id: &str, role: &str) -> Node {
    Node {
        id: NodeId(public_id.to_owned()),
        public_id: public_id.to_owned(),
        aliases: Vec::new(),
        kind: NODE_KIND_MACHINE.to_owned(),
        state: NodeState::Alive,
        reporter: None,
        metadata: BTreeMap::from([(METADATA_ROLE_KEY.to_owned(), Value::String(role.to_owned()))]),
    }
}

#[test]
fn parse_metadata_filters_decodes_exact_key_value_pairs() {
    let raw_query = build_raw_query(&[
        (NODES_QUERY_PARAMETER, METADATA_HOST_PUBLIC_ID),
        (
            METADATA_ROLE_PARAMETER,
            METADATA_ROLE_SYNTHETIC_WEB_ENCODED_VALUE,
        ),
        (METADATA_SITE_PARAMETER, METADATA_SITE_PATH_ENCODED_VALUE),
    ]);
    let filters = parse_metadata_filters(Some(&raw_query)).expect("valid metadata filters");
    assert_eq!(filters.len(), 2);
    assert_eq!(filters[0].key, METADATA_ROLE_KEY);
    assert_eq!(filters[0].value, METADATA_ROLE_SYNTHETIC_WEB_VALUE);
    assert_eq!(filters[1].key, METADATA_SITE_KEY);
    assert_eq!(filters[1].value, METADATA_SITE_PATH_VALUE);
}

#[test]
fn parse_metadata_filters_rejects_malformed_encoding() {
    let error = parse_metadata_filters(Some(METADATA_MALFORMED_QUERY))
        .expect_err("malformed metadata filter");
    assert!(matches!(
        error,
        otti_server::ServerError::InvalidRequest(detail)
            if detail == PROBLEM_DETAIL_INVALID_METADATA_FILTER
    ));
}

#[test]
fn parse_metadata_filters_rejects_empty_key_and_value() {
    for raw_query in [METADATA_EMPTY_KEY_QUERY, METADATA_EMPTY_VALUE_QUERY] {
        let error =
            parse_metadata_filters(Some(raw_query)).expect_err("empty metadata filter field");
        assert!(matches!(
            error,
            otti_server::ServerError::InvalidRequest(detail)
                if detail == PROBLEM_DETAIL_METADATA_FILTER_EMPTY
        ));
    }
}

#[test]
fn parse_metadata_filters_rejects_duplicate_keys() {
    let error = parse_metadata_filters(Some(METADATA_DUPLICATE_QUERY))
        .expect_err("duplicate metadata filter key");
    assert!(matches!(
        error,
        otti_server::ServerError::InvalidRequest(detail)
            if detail == PROBLEM_DETAIL_DUPLICATE_METADATA_FILTER
    ));
}

#[test]
fn filter_graph_restricts_violations_and_keeps_unreferenced_ones() {
    let retained = build_node(METADATA_HOST_PUBLIC_ID, METADATA_ROLE_WEB_VALUE);
    let excluded = build_node(METADATA_HOST_DB_PUBLIC_ID, METADATA_ROLE_DB_VALUE);
    let graph = Graph {
        revision: METADATA_GRAPH_REVISION.to_owned(),
        nodes: vec![retained.clone(), excluded.clone()],
        edges: vec![Edge {
            from: retained.id.clone(),
            to: excluded.id.clone(),
            kind: EdgeKind::Hosts,
            note: None,
        }],
        violations: vec![
            Violation {
                rule: METADATA_UNREFERENCED_VIOLATION_RULE.to_owned(),
                severity: Severity::Warning,
                node: None,
                key: None,
                value: None,
                candidates: Vec::new(),
            },
            Violation {
                rule: RULE_LABEL_UNKNOWN_KEY.to_owned(),
                severity: Severity::Warning,
                node: Some(retained.id.clone()),
                key: Some(METADATA_UNKNOWN_LABEL_KEY.to_owned()),
                value: None,
                candidates: Vec::new(),
            },
            Violation {
                rule: RULE_LABEL_UNKNOWN_KEY.to_owned(),
                severity: Severity::Warning,
                node: Some(excluded.id.clone()),
                key: Some(METADATA_UNKNOWN_LABEL_KEY.to_owned()),
                value: None,
                candidates: Vec::new(),
            },
        ],
    };
    let raw_query = build_raw_query(&[(METADATA_ROLE_PARAMETER, METADATA_ROLE_WEB_VALUE)]);
    let filters = parse_metadata_filters(Some(&raw_query)).expect("filters");
    let filtered = filter_graph(graph, &filters);
    assert_eq!(filtered.revision, METADATA_GRAPH_REVISION);
    assert_eq!(filtered.nodes, vec![retained]);
    assert!(filtered.edges.is_empty());
    assert_eq!(filtered.violations.len(), 2);
    assert!(
        filtered
            .violations
            .iter()
            .any(|violation| violation.node.is_none())
    );
}

#[tokio::test]
async fn nodes_accepts_metadata_only_and_intersects_query_filter() {
    let (_store, router, read_token) = build_metadata_router();
    let metadata_uri =
        build_query_uri(NODES_PATH, METADATA_ROLE_PARAMETER, METADATA_ROLE_WEB_VALUE);
    let response = send_api_request(
        router.clone(),
        Method::GET,
        &metadata_uri,
        Some(&read_token),
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let lookup: NodeLookup = serde_json::from_slice(&body).expect("node lookup JSON");
    let public_ids: Vec<&str> = lookup
        .nodes
        .iter()
        .map(|node| node.public_id.as_str())
        .collect();
    assert_eq!(
        public_ids,
        [METADATA_HOST_PUBLIC_ID, METADATA_HOST_WEB_PUBLIC_ID]
    );

    let combined_query = build_raw_query(&[
        (NODES_QUERY_PARAMETER, METADATA_HOST_WEB_PUBLIC_ID),
        (METADATA_SITE_PARAMETER, METADATA_SITE_HQ_VALUE),
    ]);
    let combined_uri = build_raw_query_uri(NODES_PATH, &combined_query);
    let response =
        send_api_request(router, Method::GET, &combined_uri, Some(&read_token), None).await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let lookup: NodeLookup = serde_json::from_slice(&body).expect("node lookup JSON");
    assert_eq!(lookup.nodes.len(), 1);
    assert_eq!(lookup.nodes[0].public_id, METADATA_HOST_WEB_PUBLIC_ID);
}

#[tokio::test]
async fn nodes_without_query_or_metadata_filter_is_invalid_request() {
    let (_store, router, read_token) = build_metadata_router();
    let response = send_api_request(router, Method::GET, NODES_PATH, Some(&read_token), None).await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
}

#[tokio::test]
async fn graph_rejects_malformed_encoded_metadata_key() {
    let (_store, router, read_token) = build_metadata_router();
    let graph_uri = build_raw_query_uri(GRAPH_PATH, METADATA_MALFORMED_ENCODED_KEY_QUERY);
    let response = send_api_request(
        router.clone(),
        Method::GET,
        &graph_uri,
        Some(&read_token),
        None,
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{graph_uri}");
    assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST, "{graph_uri}");

    let nodes_uri = build_raw_query_uri(NODES_PATH, METADATA_MALFORMED_ENCODED_KEY_QUERY);
    let response = send_api_request(router, Method::GET, &nodes_uri, Some(&read_token), None).await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{nodes_uri}");
    assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST, "{nodes_uri}");
}

#[tokio::test]
async fn read_endpoints_reject_malformed_empty_and_duplicate_metadata_filters() {
    let (_store, router, read_token) = build_metadata_router();
    let raw_queries = [
        METADATA_MALFORMED_QUERY,
        METADATA_EMPTY_KEY_QUERY,
        METADATA_EMPTY_VALUE_QUERY,
        METADATA_DUPLICATE_QUERY,
    ];
    for raw_query in raw_queries {
        let graph_uri = build_raw_query_uri(GRAPH_PATH, raw_query);
        let response = send_api_request(
            router.clone(),
            Method::GET,
            &graph_uri,
            Some(&read_token),
            None,
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{graph_uri}");
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST, "{graph_uri}");

        let query_parameter = build_query_parameter(NODES_QUERY_PARAMETER, METADATA_HOST_PUBLIC_ID);
        let combined_raw_query =
            [query_parameter.as_str(), raw_query].join(&QUERY_PARAMETER_SEPARATOR.to_string());
        let nodes_uri = build_raw_query_uri(NODES_PATH, &combined_raw_query);
        let response = send_api_request(
            router.clone(),
            Method::GET,
            &nodes_uri,
            Some(&read_token),
            None,
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{nodes_uri}");
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST, "{nodes_uri}");
    }
}

#[tokio::test]
async fn graph_metadata_filter_keeps_base_revision_and_etag() {
    let (_store, router, read_token) = build_metadata_router();
    let base_response = send_api_request(
        router.clone(),
        Method::GET,
        GRAPH_PATH,
        Some(&read_token),
        None,
    )
    .await;
    let (status, base_headers, base_body) = read_response(base_response).await;
    assert_eq!(status, StatusCode::OK);
    let base_etag = base_headers
        .get(ETAG)
        .and_then(|value| value.to_str().ok())
        .expect("base graph ETag")
        .to_owned();
    let base_graph: Graph = serde_json::from_slice(&base_body).expect("base graph JSON");

    let filtered_uri =
        build_query_uri(GRAPH_PATH, METADATA_ROLE_PARAMETER, METADATA_ROLE_WEB_VALUE);
    let response = send_api_request(
        router.clone(),
        Method::GET,
        &filtered_uri,
        Some(&read_token),
        None,
    )
    .await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get(ETAG).and_then(|value| value.to_str().ok()),
        Some(base_etag.as_str())
    );
    let graph: Graph = serde_json::from_slice(&body).expect("filtered graph JSON");
    assert_eq!(graph.revision, base_graph.revision);
    let public_ids: Vec<&str> = graph
        .nodes
        .iter()
        .map(|node| node.public_id.as_str())
        .collect();
    assert_eq!(
        public_ids,
        [METADATA_HOST_PUBLIC_ID, METADATA_HOST_WEB_PUBLIC_ID]
    );
    assert_eq!(graph.edges.len(), 1);
    assert_eq!(graph.edges[0].kind, EdgeKind::Hosts);
    assert_eq!(graph.edges[0].from, graph.nodes[0].id);
    assert_eq!(graph.edges[0].to, graph.nodes[1].id);

    let not_modified_response = send_api_request_with_header(
        router,
        Method::GET,
        &filtered_uri,
        Some(&read_token),
        IF_NONE_MATCH,
        &base_etag,
    )
    .await;
    let (status, headers, body) = read_response(not_modified_response).await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert!(body.is_empty());
    assert_eq!(
        headers.get(ETAG).and_then(|value| value.to_str().ok()),
        Some(base_etag.as_str())
    );
}

#[tokio::test]
async fn graph_metadata_filter_with_no_matches_returns_empty_collections() {
    let (_store, router, read_token) = build_metadata_router();
    let base_response = send_api_request(
        router.clone(),
        Method::GET,
        GRAPH_PATH,
        Some(&read_token),
        None,
    )
    .await;
    let (status, base_headers, base_body) = read_response(base_response).await;
    assert_eq!(status, StatusCode::OK);
    let base_etag = base_headers
        .get(ETAG)
        .and_then(|value| value.to_str().ok())
        .expect("base graph ETag")
        .to_owned();
    let base_graph: Graph = serde_json::from_slice(&base_body).expect("base graph JSON");

    let filtered_uri = build_query_uri(
        GRAPH_PATH,
        METADATA_ROLE_PARAMETER,
        METADATA_ROLE_MISSING_VALUE,
    );
    let response =
        send_api_request(router, Method::GET, &filtered_uri, Some(&read_token), None).await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get(ETAG).and_then(|value| value.to_str().ok()),
        Some(base_etag.as_str())
    );
    let graph: Graph = serde_json::from_slice(&body).expect("empty graph JSON");
    assert_eq!(graph.revision, base_graph.revision);
    assert!(graph.nodes.is_empty());
    assert!(graph.edges.is_empty());
    assert!(graph.violations.is_empty());
}

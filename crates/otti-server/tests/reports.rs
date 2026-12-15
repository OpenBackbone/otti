//! Report ingestion, heartbeat and leaving endpoints.

mod common;

use std::path::PathBuf;

use axum::http::{Method, StatusCode};
use common::constant::*;
use common::{
    build_test_config, build_test_state_with_config, parse_json_fixture, read_problem_response,
    read_response, send_api_request, serialize_request,
};
use otti_api::constant::{
    PROBLEM_CODE_FORBIDDEN, PROBLEM_CODE_INVALID_REQUEST, PROBLEM_CODE_METADATA_TOO_LARGE,
    PROBLEM_CODE_PAYLOAD_TOO_LARGE, PROBLEM_CODE_UNAUTHORIZED,
    PROBLEM_CODE_UNSUPPORTED_REPORT_FORMAT,
};
use otti_api::{
    Graph, Heartbeat, HeartbeatReply, Leaving, NodeState, Report, ReporterId, TokenScope,
    compute_snapshot_hash, derive_node_identity,
};
use otti_core::graph::build_graph;
use otti_core::store::{LeaseFlag, NewToken};
use otti_server::build_router;
use otti_server::constant::{HEARTBEAT_PATH, LEAVING_PATH, REPORTS_PATH};
use otti_server::state::AppState;

fn build_identity_hash(machine_id: &[u8]) -> String {
    derive_node_identity(machine_id).expect("derive node identity")
}

fn parse_report() -> Report {
    serde_json::from_str(REPORT_JSON).expect("valid report fixture")
}

fn create_collect_token(state: &AppState, reporter_id: &str) -> String {
    state
        .store
        .create_token(
            &NewToken {
                scope: TokenScope::Collect,
                reporter_id: Some(ReporterId(reporter_id.to_owned())),
                expires_at: None,
            },
            state.get_now(),
        )
        .expect("create collect token")
        .token
}

fn build_heartbeat(report: &Report, snapshot_hash: &str) -> Heartbeat {
    Heartbeat {
        instance_id: report.instance_id,
        sequence: TEST_HEARTBEAT_SEQUENCE,
        snapshot_hash: snapshot_hash.to_owned(),
        sent_at: report.sent_at,
    }
}

fn build_leaving(report: &Report) -> Leaving {
    Leaving {
        instance_id: report.instance_id,
    }
}

fn build_ingestion_bodies(report: &Report) -> [(&'static str, serde_json::Value); 3] {
    [
        (REPORTS_PATH, parse_json_fixture(REPORT_JSON)),
        (
            HEARTBEAT_PATH,
            serialize_request(&build_heartbeat(report, TEST_NO_REPORT_SNAPSHOT_HASH)),
        ),
        (LEAVING_PATH, serialize_request(&build_leaving(report))),
    ]
}

fn load_graph(state: &AppState) -> Graph {
    let inputs = state.store.load().expect("load store inputs");
    build_graph(
        &inputs,
        state.get_now(),
        state.server_boot,
        &state.config.core,
    )
}

#[tokio::test]
async fn report_is_stored_and_graph_shows_node() {
    let state =
        build_test_state_with_config(build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)));
    let router = build_router(state.clone());
    let reporter_id = build_identity_hash(TEST_MACHINE_ID);
    let token = create_collect_token(&state, &reporter_id);

    let response = send_api_request(
        router,
        Method::POST,
        REPORTS_PATH,
        Some(&token),
        Some(parse_json_fixture(REPORT_JSON)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty());

    let graph = load_graph(&state);
    assert!(
        graph
            .nodes
            .iter()
            .any(|node| node.public_id == TEST_REPORT_HOST_NAME)
    );
}

#[tokio::test]
async fn reporter_comes_from_token() {
    let state =
        build_test_state_with_config(build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)));
    let router = build_router(state.clone());
    let reporter_id = build_identity_hash(TEST_OTHER_MACHINE_ID);
    let token = create_collect_token(&state, &reporter_id);

    let response = send_api_request(
        router,
        Method::POST,
        REPORTS_PATH,
        Some(&token),
        Some(parse_json_fixture(REPORT_JSON)),
    )
    .await;
    let (status, _, _) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let inputs = state.store.load().expect("load store inputs");
    assert_eq!(inputs.reports.len(), 1);
    assert_eq!(inputs.reports[0].reporter, ReporterId(reporter_id));
    assert_eq!(inputs.reports[0].report.subject.name, TEST_REPORT_HOST_NAME);
}

#[tokio::test]
async fn missing_token_is_unauthorized_on_ingestion_endpoints() {
    let state =
        build_test_state_with_config(build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)));
    let report = parse_report();
    for (path, body) in build_ingestion_bodies(&report) {
        let router = build_router(state.clone());
        let response = send_api_request(router, Method::POST, path, None, Some(body)).await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "path {path}");
        assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED, "path {path}");
    }
}

#[tokio::test]
async fn read_token_is_forbidden_on_ingestion_endpoints() {
    let state =
        build_test_state_with_config(build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)));
    let read_token = state
        .store
        .create_token(
            &NewToken {
                scope: TokenScope::Read,
                reporter_id: None,
                expires_at: None,
            },
            state.get_now(),
        )
        .expect("create read token")
        .token;
    let report = parse_report();
    for (path, body) in build_ingestion_bodies(&report) {
        let router = build_router(state.clone());
        let response =
            send_api_request(router, Method::POST, path, Some(&read_token), Some(body)).await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "path {path}");
        assert_eq!(problem.code, PROBLEM_CODE_FORBIDDEN, "path {path}");
    }
}

#[tokio::test]
async fn report_with_unknown_field_is_invalid_request() {
    let state =
        build_test_state_with_config(build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)));
    let router = build_router(state.clone());
    let reporter_id = build_identity_hash(TEST_MACHINE_ID);
    let token = create_collect_token(&state, &reporter_id);

    let response = send_api_request(
        router,
        Method::POST,
        REPORTS_PATH,
        Some(&token),
        Some(parse_json_fixture(REPORT_UNKNOWN_FIELD_JSON)),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
}

#[tokio::test]
async fn report_with_unsupported_format_is_rejected() {
    let state =
        build_test_state_with_config(build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)));
    let router = build_router(state.clone());
    let reporter_id = build_identity_hash(TEST_MACHINE_ID);
    let token = create_collect_token(&state, &reporter_id);
    let mut report = parse_report();
    report.format = TEST_UNSUPPORTED_REPORT_FORMAT;

    let response = send_api_request(
        router,
        Method::POST,
        REPORTS_PATH,
        Some(&token),
        Some(serialize_request(&report)),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(problem.code, PROBLEM_CODE_UNSUPPORTED_REPORT_FORMAT);
}

#[tokio::test]
async fn report_with_metadata_over_configured_limit_is_rejected() {
    let mut config = build_test_config(PathBuf::from(TEST_STATE_DIRECTORY));
    config.core.max_metadata_bytes = TEST_SMALL_METADATA_LIMIT_BYTES;
    let state = build_test_state_with_config(config);
    let router = build_router(state.clone());
    let reporter_id = build_identity_hash(TEST_MACHINE_ID);
    let token = create_collect_token(&state, &reporter_id);

    let response = send_api_request(
        router,
        Method::POST,
        REPORTS_PATH,
        Some(&token),
        Some(parse_json_fixture(REPORT_JSON)),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(problem.code, PROBLEM_CODE_METADATA_TOO_LARGE);
}

#[tokio::test]
async fn report_body_over_request_limit_is_rejected() {
    let mut config = build_test_config(PathBuf::from(TEST_STATE_DIRECTORY));
    config.max_request_body_bytes = TINY_MAX_REQUEST_BODY_BYTES;
    let state = build_test_state_with_config(config);
    let router = build_router(state.clone());
    let reporter_id = build_identity_hash(TEST_MACHINE_ID);
    let token = create_collect_token(&state, &reporter_id);

    let response = send_api_request(
        router,
        Method::POST,
        REPORTS_PATH,
        Some(&token),
        Some(parse_json_fixture(REPORT_JSON)),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(problem.code, PROBLEM_CODE_PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn heartbeat_wants_snapshot_until_report_matches_hash() {
    let state =
        build_test_state_with_config(build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)));
    let router = build_router(state.clone());
    let reporter_id = build_identity_hash(TEST_MACHINE_ID);
    let token = create_collect_token(&state, &reporter_id);
    let report = parse_report();

    let response = send_api_request(
        router.clone(),
        Method::POST,
        HEARTBEAT_PATH,
        Some(&token),
        Some(serialize_request(&build_heartbeat(
            &report,
            TEST_NO_REPORT_SNAPSHOT_HASH,
        ))),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let reply: HeartbeatReply = serde_json::from_slice(&body).expect("heartbeat reply JSON");
    assert!(reply.want_snapshot);

    let response = send_api_request(
        router.clone(),
        Method::POST,
        REPORTS_PATH,
        Some(&token),
        Some(parse_json_fixture(REPORT_JSON)),
    )
    .await;
    let (status, _, _) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let snapshot_hash = compute_snapshot_hash(&report);
    let response = send_api_request(
        router,
        Method::POST,
        HEARTBEAT_PATH,
        Some(&token),
        Some(serialize_request(&build_heartbeat(&report, &snapshot_hash))),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let reply: HeartbeatReply = serde_json::from_slice(&body).expect("heartbeat reply JSON");
    assert!(!reply.want_snapshot);
}

#[tokio::test]
async fn leaving_marks_lease_leaving_and_node_stopped() {
    let state =
        build_test_state_with_config(build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)));
    let router = build_router(state.clone());
    let reporter_id = build_identity_hash(TEST_MACHINE_ID);
    let token = create_collect_token(&state, &reporter_id);
    let report = parse_report();

    let response = send_api_request(
        router.clone(),
        Method::POST,
        REPORTS_PATH,
        Some(&token),
        Some(parse_json_fixture(REPORT_JSON)),
    )
    .await;
    let (status, _, _) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let response = send_api_request(
        router.clone(),
        Method::POST,
        HEARTBEAT_PATH,
        Some(&token),
        Some(serialize_request(&build_heartbeat(
            &report,
            &compute_snapshot_hash(&report),
        ))),
    )
    .await;
    let (status, _, _) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);

    let response = send_api_request(
        router,
        Method::POST,
        LEAVING_PATH,
        Some(&token),
        Some(serialize_request(&build_leaving(&report))),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty());

    let inputs = state.store.load().expect("load store inputs");
    let leases = inputs.leases.expect("leases loaded");
    assert_eq!(leases.len(), 1);
    assert_eq!(leases[0].reporter, ReporterId(reporter_id));
    assert_eq!(leases[0].flag, LeaseFlag::Leaving);

    let graph = load_graph(&state);
    let node = graph
        .nodes
        .iter()
        .find(|node| node.public_id == TEST_REPORT_HOST_NAME)
        .expect("reported node in graph");
    assert_eq!(node.state, NodeState::Stopped);
}

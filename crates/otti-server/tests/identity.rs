//! Identity decision endpoints: links, unlink, conflict resolution and scopes.

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::http::{Method, StatusCode};
use common::constant::*;
use common::{
    build_store_with_reports, build_test_config, build_test_reporter_id,
    build_test_state_with_store, build_test_timestamp, create_test_token, parse_json_fixture,
    read_problem_response, read_response, seed_test_report, send_api_request, serialize_request,
};
use otti_api::constant::{
    PROBLEM_CODE_FORBIDDEN, PROBLEM_CODE_INVALID_REQUEST, PROBLEM_CODE_UNAUTHORIZED,
    PROBLEM_CODE_UNKNOWN_INSTANCE,
};
use otti_api::{
    ConflictResolveRequest, EdgeKind, Graph, Heartbeat, IdentityLinkRequest, NodeState, ReporterId,
    TokenScope,
};
use otti_core::constant::RULE_IDENTITY_PROPOSED;
use otti_core::store::Store;
use otti_server::build_router;
use otti_server::constant::{CONFLICT_RESOLVE_PATH, GRAPH_PATH, IDENTITY_LINKS_PATH};
use uuid::Uuid;

fn build_router_from_store(store: Arc<Store>) -> Router {
    let state = build_test_state_with_store(
        store,
        build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)),
        FIXED_NOW_SECONDS,
    );
    build_router(state)
}

async fn fetch_graph(router: Router, read_token: &str) -> Graph {
    let response = send_api_request(router, Method::GET, GRAPH_PATH, Some(read_token), None).await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    serde_json::from_slice(&body).expect("graph JSON")
}

fn record_test_heartbeat(
    store: &Store,
    reporter: &ReporterId,
    instance_id: Uuid,
    now_seconds: i64,
) {
    let now = build_test_timestamp(now_seconds);
    let heartbeat = Heartbeat {
        instance_id,
        sequence: TEST_HEARTBEAT_SEQUENCE,
        snapshot_hash: TEST_SNAPSHOT_HASH.to_owned(),
        sent_at: now,
    };
    store
        .record_heartbeat(reporter, &heartbeat, now)
        .expect("record heartbeat");
}

#[tokio::test]
async fn identity_link_merges_and_unlink_reverses() {
    let store = build_store_with_reports(&READ_REPORT_FIXTURES);
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let host_reporter = build_test_reporter_id(TEST_MACHINE_ID);
    let subject_reporter = build_test_reporter_id(TEST_SUBJECT_MACHINE_ID);
    let admin_token = create_test_token(&store, TokenScope::Admin, None, now);
    let read_token = create_test_token(&store, TokenScope::Read, None, now);
    let router = build_router_from_store(store);

    let before = fetch_graph(router.clone(), &read_token).await;
    assert!(
        before
            .nodes
            .iter()
            .any(|node| node.public_id == HOST_A_CHILD_VM_PUBLIC_ID)
    );
    let subject_node = before
        .nodes
        .iter()
        .find(|node| node.public_id == VM_A1_PUBLIC_ID)
        .expect("VM subject before link");
    assert!(subject_node.aliases.is_empty());

    let link_request = IdentityLinkRequest {
        subject_reporter: subject_reporter.clone(),
        host_reporter: host_reporter.clone(),
        child_key: HOST_A_CHILD_VM_KEY.to_owned(),
    };
    let response = send_api_request(
        router.clone(),
        Method::POST,
        IDENTITY_LINKS_PATH,
        Some(&admin_token),
        Some(serialize_request(&link_request)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty());

    let after_link = fetch_graph(router.clone(), &read_token).await;
    let merged = after_link
        .nodes
        .iter()
        .find(|node| node.public_id == VM_A1_PUBLIC_ID)
        .expect("merged VM node");
    assert_eq!(merged.aliases, vec![HOST_A_CHILD_VM_PUBLIC_ID.to_owned()]);
    assert!(
        !after_link
            .nodes
            .iter()
            .any(|node| node.public_id == HOST_A_CHILD_VM_PUBLIC_ID)
    );
    assert!(
        !after_link
            .violations
            .iter()
            .any(|violation| violation.rule == RULE_IDENTITY_PROPOSED)
    );
    let host_node = after_link
        .nodes
        .iter()
        .find(|node| node.public_id == TEST_REPORT_HOST_NAME)
        .expect("host node");
    assert!(after_link.edges.iter().any(|edge| edge.from == host_node.id
        && edge.to == merged.id
        && edge.kind == EdgeKind::Hosts));

    let delete_uri = format!(
        "{IDENTITY_LINKS_PATH}{URI_PATH_SEPARATOR}{}",
        subject_reporter.0
    );
    let response = send_api_request(
        router.clone(),
        Method::DELETE,
        &delete_uri,
        Some(&admin_token),
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty());

    let after_unlink = fetch_graph(router, &read_token).await;
    assert!(
        after_unlink
            .nodes
            .iter()
            .any(|node| node.public_id == HOST_A_CHILD_VM_PUBLIC_ID)
    );
    let subject_node = after_unlink
        .nodes
        .iter()
        .find(|node| node.public_id == VM_A1_PUBLIC_ID)
        .expect("VM subject after unlink");
    assert!(subject_node.aliases.is_empty());
    assert!(
        after_unlink
            .violations
            .iter()
            .any(|violation| violation.rule == RULE_IDENTITY_PROPOSED)
    );
}

#[tokio::test]
async fn identity_link_validates_reporter_hashes_and_child_key() {
    let store = build_store_with_reports(&READ_REPORT_FIXTURES);
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let admin_token = create_test_token(&store, TokenScope::Admin, None, now);
    let router = build_router_from_store(store);
    let host_reporter = build_test_reporter_id(TEST_MACHINE_ID);
    let subject_reporter = build_test_reporter_id(TEST_SUBJECT_MACHINE_ID);
    let invalid_requests = [
        IdentityLinkRequest {
            subject_reporter: ReporterId(SHORT_IDENTITY_HASH.to_owned()),
            host_reporter: host_reporter.clone(),
            child_key: HOST_A_CHILD_VM_KEY.to_owned(),
        },
        IdentityLinkRequest {
            subject_reporter: ReporterId(subject_reporter.0.to_uppercase()),
            host_reporter: host_reporter.clone(),
            child_key: HOST_A_CHILD_VM_KEY.to_owned(),
        },
        IdentityLinkRequest {
            subject_reporter: subject_reporter.clone(),
            host_reporter: ReporterId(EMPTY_VALUE.to_owned()),
            child_key: HOST_A_CHILD_VM_KEY.to_owned(),
        },
        IdentityLinkRequest {
            subject_reporter: subject_reporter.clone(),
            host_reporter: host_reporter.clone(),
            child_key: EMPTY_VALUE.to_owned(),
        },
    ];
    for request in invalid_requests {
        let response = send_api_request(
            router.clone(),
            Method::POST,
            IDENTITY_LINKS_PATH,
            Some(&admin_token),
            Some(serialize_request(&request)),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
    }

    let invalid_delete_uri =
        format!("{IDENTITY_LINKS_PATH}{URI_PATH_SEPARATOR}{SHORT_IDENTITY_HASH}");
    let response = send_api_request(
        router.clone(),
        Method::DELETE,
        &invalid_delete_uri,
        Some(&admin_token),
        None,
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);

    let invalid_resolve = ConflictResolveRequest {
        reporter: ReporterId(SHORT_IDENTITY_HASH.to_owned()),
        instance_id: Uuid::from_u128(TEST_FIRST_INSTANCE_BITS),
    };
    let response = send_api_request(
        router,
        Method::POST,
        CONFLICT_RESOLVE_PATH,
        Some(&admin_token),
        Some(serialize_request(&invalid_resolve)),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
}

#[tokio::test]
async fn resolve_conflict_clears_conflict_and_unknown_instance_conflicts() {
    let store = Arc::new(Store::open_in_memory().expect("open in-memory store"));
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let host_reporter = seed_test_report(&store, TEST_MACHINE_ID, REPORT_HOST_A_JSON, now);
    let first_instance = Uuid::from_u128(TEST_FIRST_INSTANCE_BITS);
    let second_instance = Uuid::from_u128(TEST_SECOND_INSTANCE_BITS);
    record_test_heartbeat(
        &store,
        &host_reporter,
        first_instance,
        CONFLICT_FIRST_HEARTBEAT_SECONDS,
    );
    record_test_heartbeat(
        &store,
        &host_reporter,
        second_instance,
        CONFLICT_SECOND_HEARTBEAT_SECONDS,
    );
    record_test_heartbeat(
        &store,
        &host_reporter,
        first_instance,
        CONFLICT_SUPERSEDED_HEARTBEAT_SECONDS,
    );
    let admin_token = create_test_token(&store, TokenScope::Admin, None, now);
    let read_token = create_test_token(&store, TokenScope::Read, None, now);
    let router = build_router_from_store(store);

    let conflicted = fetch_graph(router.clone(), &read_token).await;
    let host_node = conflicted
        .nodes
        .iter()
        .find(|node| node.public_id == TEST_REPORT_HOST_NAME)
        .expect("conflicted host node");
    assert_eq!(host_node.state, NodeState::Conflict);

    let resolve_request = ConflictResolveRequest {
        reporter: host_reporter.clone(),
        instance_id: second_instance,
    };
    let response = send_api_request(
        router.clone(),
        Method::POST,
        CONFLICT_RESOLVE_PATH,
        Some(&admin_token),
        Some(serialize_request(&resolve_request)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty());

    let resolved = fetch_graph(router.clone(), &read_token).await;
    let host_node = resolved
        .nodes
        .iter()
        .find(|node| node.public_id == TEST_REPORT_HOST_NAME)
        .expect("resolved host node");
    assert_eq!(host_node.state, NodeState::Alive);

    let unknown_request = ConflictResolveRequest {
        reporter: host_reporter,
        instance_id: Uuid::from_u128(TEST_UNKNOWN_INSTANCE_BITS),
    };
    let response = send_api_request(
        router,
        Method::POST,
        CONFLICT_RESOLVE_PATH,
        Some(&admin_token),
        Some(serialize_request(&unknown_request)),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(problem.code, PROBLEM_CODE_UNKNOWN_INSTANCE);
}

#[tokio::test]
async fn identity_requests_with_unknown_fields_are_invalid_request() {
    let store = build_store_with_reports(&READ_REPORT_FIXTURES);
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let admin_token = create_test_token(&store, TokenScope::Admin, None, now);
    let router = build_router_from_store(store);
    for (path, fixture) in [
        (IDENTITY_LINKS_PATH, IDENTITY_LINK_UNKNOWN_FIELD_JSON),
        (CONFLICT_RESOLVE_PATH, CONFLICT_RESOLVE_UNKNOWN_FIELD_JSON),
    ] {
        let response = send_api_request(
            router.clone(),
            Method::POST,
            path,
            Some(&admin_token),
            Some(parse_json_fixture(fixture)),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST, "{path}");
    }
}

#[tokio::test]
async fn admin_identity_endpoints_require_admin_scope() {
    let store = build_store_with_reports(&READ_REPORT_FIXTURES);
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let host_reporter = build_test_reporter_id(TEST_MACHINE_ID);
    let subject_reporter = build_test_reporter_id(TEST_SUBJECT_MACHINE_ID);
    let read_token = create_test_token(&store, TokenScope::Read, None, now);
    let collect_token = create_test_token(
        &store,
        TokenScope::Collect,
        Some(host_reporter.clone()),
        now,
    );
    let router = build_router_from_store(store);
    let link_body = serialize_request(&IdentityLinkRequest {
        subject_reporter: subject_reporter.clone(),
        host_reporter: host_reporter.clone(),
        child_key: HOST_A_CHILD_VM_KEY.to_owned(),
    });
    let resolve_body = serialize_request(&ConflictResolveRequest {
        reporter: host_reporter,
        instance_id: Uuid::from_u128(TEST_FIRST_INSTANCE_BITS),
    });
    let delete_uri = format!(
        "{IDENTITY_LINKS_PATH}{URI_PATH_SEPARATOR}{}",
        subject_reporter.0
    );
    let requests = [
        (
            Method::POST,
            IDENTITY_LINKS_PATH.to_owned(),
            Some(link_body),
        ),
        (Method::DELETE, delete_uri, None),
        (
            Method::POST,
            CONFLICT_RESOLVE_PATH.to_owned(),
            Some(resolve_body),
        ),
    ];
    for (method, uri, body) in &requests {
        let response =
            send_api_request(router.clone(), method.clone(), uri, None, body.clone()).await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
        assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
        for token in [&read_token, &collect_token] {
            let response = send_api_request(
                router.clone(),
                method.clone(),
                uri,
                Some(token),
                body.clone(),
            )
            .await;
            let (status, problem) = read_problem_response(response).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}");
            assert_eq!(problem.code, PROBLEM_CODE_FORBIDDEN);
        }
    }
}

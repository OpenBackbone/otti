//! Coordination change endpoints: overlap, overrides, leases, scopes and ETag.

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::http::header::{ETAG, IF_NONE_MATCH, VARY};
use axum::http::{Method, StatusCode};
use common::constant::*;
use common::{
    assert_response_header, build_matching_if_none_match_values, build_test_config,
    build_test_reporter_id, build_test_state_with_store, build_test_timestamp, create_test_token,
    read_problem_response, read_response, seed_test_report, send_api_request,
    send_api_request_with_header, serialize_request,
};
use otti_api::constant::{
    PROBLEM_CODE_CHANGE_CONFLICT, PROBLEM_CODE_CHANGE_INVALID_LEASE, PROBLEM_CODE_CHANGE_NOT_FOUND,
    PROBLEM_CODE_CHANGE_NOT_OPEN, PROBLEM_CODE_CHANGE_TOUCH_AMBIGUOUS,
    PROBLEM_CODE_CHANGE_TOUCH_NOT_FOUND, PROBLEM_CODE_FORBIDDEN, PROBLEM_CODE_INVALID_REQUEST,
};
use otti_api::{
    BlastRadiusSource, Change, ChangeOpenRequest, ChangeOpenResponse, ChangeRenewRequest,
    ChangeState, EdgeKind, ImpactEntry, PathStep, Problem, Report, TokenScope,
};
use otti_core::constant::DEFAULT_MAX_CHANGE_LEASE_SECONDS;
use otti_core::identifiers::build_node_id;
use otti_core::store::Store;
use otti_server::build_router;
use otti_server::constant::{
    CHANGE_ABANDON_PATH, CHANGE_CLOSE_PATH, CHANGE_PATH, CHANGE_RENEW_PATH, CHANGES_PATH,
    ENTITY_TAG_QUOTE, PROBLEM_DETAIL_CHANGE_ACTOR_EMPTY, PROBLEM_DETAIL_CHANGE_INTENT_EMPTY,
    PROBLEM_DETAIL_CHANGE_OVERRIDE_REASON_EMPTY, PROBLEM_DETAIL_CHANGE_TOUCHES_EMPTY,
    VARY_AUTHORIZATION,
};

/// Shared store, router and tokens of the change API tests.
struct ChangeTestContext {
    store: Arc<Store>,
    router: Router,
    read_token: String,
    write_token: String,
    other_write_token: String,
    admin_token: String,
}

fn build_router_at(store: Arc<Store>, now_seconds: i64) -> Router {
    let state = build_test_state_with_store(
        store,
        build_test_config(PathBuf::from(TEST_STATE_DIRECTORY)),
        now_seconds,
    );
    build_router(state)
}

fn build_context_from_store(store: Arc<Store>, now_seconds: i64) -> ChangeTestContext {
    let token_time = build_test_timestamp(FIXED_NOW_SECONDS);
    let read_token = create_test_token(&store, TokenScope::Read, None, token_time);
    let write_token = create_test_token(&store, TokenScope::Write, None, token_time);
    let other_write_token = create_test_token(&store, TokenScope::Write, None, token_time);
    let admin_token = create_test_token(&store, TokenScope::Admin, None, token_time);
    let router = build_router_at(store.clone(), now_seconds);
    ChangeTestContext {
        store,
        router,
        read_token,
        write_token,
        other_write_token,
        admin_token,
    }
}

fn build_context_with_reports_at(reports: &[(&[u8], &str)], now_seconds: i64) -> ChangeTestContext {
    let store = Arc::new(Store::open_in_memory().expect("open in-memory store"));
    let seed_time = build_test_timestamp(FIXED_NOW_SECONDS);
    for (machine_id, report_json) in reports {
        seed_test_report(&store, machine_id, report_json, seed_time);
    }
    build_context_from_store(store, now_seconds)
}

fn build_context_at(now_seconds: i64) -> ChangeTestContext {
    build_context_with_reports_at(&[(TEST_MACHINE_ID, REPORT_HOST_A_JSON)], now_seconds)
}

fn build_context() -> ChangeTestContext {
    build_context_at(FIXED_NOW_SECONDS)
}

fn build_open_request(
    intent: &str,
    touches: &[&str],
    lease_seconds: Option<u32>,
    override_reason: Option<&str>,
) -> ChangeOpenRequest {
    ChangeOpenRequest {
        intent: intent.to_owned(),
        actor: CHANGE_ACTOR.to_owned(),
        touches: touches.iter().map(|touch| (*touch).to_owned()).collect(),
        lease_seconds,
        override_reason: override_reason.map(str::to_owned),
    }
}

fn build_open_request_with_actor(actor: &str, intent: &str, touches: &[&str]) -> ChangeOpenRequest {
    ChangeOpenRequest {
        actor: actor.to_owned(),
        ..build_open_request(intent, touches, None, None)
    }
}

fn build_change_uri(template: &str, change_id: &str) -> String {
    template.replace(PATH_ID_PLACEHOLDER, change_id)
}

async fn open_change_response_ok(
    router: &Router,
    token: &str,
    request: &ChangeOpenRequest,
) -> ChangeOpenResponse {
    let response = send_api_request(
        router.clone(),
        Method::POST,
        CHANGES_PATH,
        Some(token),
        Some(serialize_request(request)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    serde_json::from_slice(&body).expect("change open response JSON")
}

async fn open_change_ok(router: &Router, token: &str, request: &ChangeOpenRequest) -> Change {
    open_change_response_ok(router, token, request).await.change
}

fn assert_plain_change_body(body: &[u8]) -> Change {
    let wire: serde_json::Value = serde_json::from_slice(body).expect("plain change JSON");
    assert!(
        wire.get(CHANGE_BLAST_RADIUS_JSON_KEY).is_none(),
        "plain change responses must not include blast_radius"
    );
    serde_json::from_value(wire).expect("plain change")
}

fn assert_plain_changes_body(body: &[u8]) -> Vec<Change> {
    let wire: serde_json::Value = serde_json::from_slice(body).expect("plain changes JSON");
    let changes = wire.as_array().expect("changes JSON array");
    for change in changes {
        assert!(
            change.get(CHANGE_BLAST_RADIUS_JSON_KEY).is_none(),
            "change list responses must not include blast_radius"
        );
    }
    serde_json::from_value(wire).expect("plain changes")
}

async fn fetch_change(router: &Router, token: &str, change_id: &str) -> Change {
    let uri = build_change_uri(CHANGE_PATH, change_id);
    let response = send_api_request(router.clone(), Method::GET, &uri, Some(token), None).await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_plain_change_body(&body)
}

async fn fetch_changes(router: &Router, token: &str) -> (String, Vec<Change>) {
    let response =
        send_api_request(router.clone(), Method::GET, CHANGES_PATH, Some(token), None).await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_response_header(&headers, VARY, VARY_AUTHORIZATION);
    let entity_tag = headers
        .get(ETAG)
        .expect("changes response ETag")
        .to_str()
        .expect("text ETag")
        .to_owned();
    let changes = assert_plain_changes_body(&body);
    (entity_tag, changes)
}

async fn post_change_action(
    router: &Router,
    token: &str,
    template: &str,
    change_id: &str,
    body: Option<serde_json::Value>,
) -> axum::response::Response {
    let uri = build_change_uri(template, change_id);
    send_api_request(router.clone(), Method::POST, &uri, Some(token), body).await
}

fn replace_host_report_without_database(store: &Store, now_seconds: i64) {
    let reporter = build_test_reporter_id(TEST_MACHINE_ID);
    let mut report: Report =
        serde_json::from_str(REPORT_HOST_A_JSON).expect("valid host report fixture");
    report
        .children
        .retain(|child| child.key != HOST_A_CHILD_DB_KEY);
    store
        .put_report(&reporter, &report, build_test_timestamp(now_seconds))
        .expect("store report without database");
}

#[tokio::test]
async fn open_change_returns_created_and_conflict_lists_conflicts() {
    let context = build_context();
    let first = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(CHANGE_INTENT, &[HOST_A_CHILD_DB_PUBLIC_ID], None, None),
    )
    .await;
    assert_eq!(first.state, ChangeState::Open);

    let response = send_api_request(
        context.router.clone(),
        Method::POST,
        CHANGES_PATH,
        Some(&context.write_token),
        Some(serialize_request(&build_open_request(
            CHANGE_INTENT_OTHER,
            &[HOST_A_CHILD_WEB_PUBLIC_ID],
            None,
            None,
        ))),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(problem.code, PROBLEM_CODE_CHANGE_CONFLICT);
    assert_eq!(problem.conflicts, vec![first.id.clone()]);

    let disjoint = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT_OTHER,
            &[HOST_A_CHILD_VM_PUBLIC_ID],
            None,
            None,
        ),
    )
    .await;
    assert_eq!(disjoint.state, ChangeState::Open);
}

#[tokio::test]
async fn open_change_returns_flattened_change_and_grouped_blast_radius() {
    let context = build_context();
    let request = build_open_request(CHANGE_INTENT, &[HOST_A_CHILD_DB_PUBLIC_ID], None, None);
    let response = send_api_request(
        context.router.clone(),
        Method::POST,
        CHANGES_PATH,
        Some(&context.write_token),
        Some(serialize_request(&request)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let wire: serde_json::Value = serde_json::from_slice(&body).expect("open response JSON");
    assert!(wire.get(CHANGE_ID_JSON_KEY).is_some());
    assert!(wire.get(CHANGE_NESTED_JSON_KEY).is_none());
    assert!(wire.get(CHANGE_BLAST_RADIUS_JSON_KEY).is_some());
    let response: ChangeOpenResponse = serde_json::from_value(wire).expect("change open response");
    let stored = fetch_change(&context.router, &context.read_token, &response.change.id).await;
    assert_eq!(stored, response.change);

    let database_node = build_node_id(
        &build_test_reporter_id(TEST_MACHINE_ID),
        Some(HOST_A_CHILD_DB_KEY),
    );
    let web_node = build_node_id(
        &build_test_reporter_id(TEST_MACHINE_ID),
        Some(HOST_A_CHILD_WEB_KEY),
    );
    assert_eq!(
        response.blast_radius,
        vec![BlastRadiusSource {
            node: database_node,
            public_id: HOST_A_CHILD_DB_PUBLIC_ID.to_owned(),
            entries: vec![ImpactEntry {
                node: web_node.clone(),
                public_id: HOST_A_CHILD_WEB_PUBLIC_ID.to_owned(),
                path: vec![PathStep {
                    edge: EdgeKind::DependsOn,
                    node: web_node,
                }],
            }],
        }]
    );
}

#[tokio::test]
async fn concurrent_overlapping_opens_create_exactly_one_change() {
    let context = build_context();
    let mut handles = Vec::new();
    for _ in 0..CONCURRENT_CHANGE_OPEN_COUNT {
        let router = context.router.clone();
        let token = context.write_token.clone();
        let request = build_open_request(CHANGE_INTENT, &[HOST_A_CHILD_DB_PUBLIC_ID], None, None);
        handles.push(tokio::spawn(async move {
            let response = send_api_request(
                router,
                Method::POST,
                CHANGES_PATH,
                Some(&token),
                Some(serialize_request(&request)),
            )
            .await;
            let (status, _, body) = read_response(response).await;
            match status {
                StatusCode::CREATED => {
                    let response: ChangeOpenResponse =
                        serde_json::from_slice(&body).expect("change open response JSON");
                    Some(response.change)
                }
                StatusCode::CONFLICT => {
                    let problem: Problem = serde_json::from_slice(&body).expect("problem JSON");
                    assert_eq!(problem.code, PROBLEM_CODE_CHANGE_CONFLICT);
                    None
                }
                other => panic!("unexpected status {other}"),
            }
        }));
    }
    let mut created = Vec::new();
    for handle in handles {
        if let Some(change) = handle.await.expect("change open task") {
            created.push(change);
        }
    }
    assert_eq!(created.len(), 1);
    let (_, changes) = fetch_changes(&context.router, &context.read_token).await;
    assert_eq!(changes.len(), 1);
}

#[tokio::test]
async fn override_records_overridden_changes() {
    let context = build_context();
    let first = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(CHANGE_INTENT, &[HOST_A_CHILD_DB_PUBLIC_ID], None, None),
    )
    .await;
    let second = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT_OTHER,
            &[HOST_A_CHILD_WEB_PUBLIC_ID],
            None,
            Some(CHANGE_OVERRIDE_REASON),
        ),
    )
    .await;
    assert_eq!(
        second.override_reason.as_deref(),
        Some(CHANGE_OVERRIDE_REASON)
    );
    assert_eq!(second.overrides, vec![first.id.clone()]);
    let (_, changes) = fetch_changes(&context.router, &context.read_token).await;
    assert_eq!(changes.len(), 2);
}

#[tokio::test]
async fn expired_change_reads_abandoned_and_does_not_block() {
    let context = build_context();
    let change = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT,
            &[HOST_A_CHILD_DB_PUBLIC_ID],
            Some(CHANGE_SHORT_LEASE_SECONDS),
            None,
        ),
    )
    .await;
    let later_router = build_router_at(context.store.clone(), T_CHANGE_EXPIRED_SECONDS);

    let stored = fetch_change(&later_router, &context.read_token, &change.id).await;
    assert_eq!(stored.state, ChangeState::Abandoned);
    assert_eq!(stored.closed_at, None);
    let (_, changes) = fetch_changes(&later_router, &context.read_token).await;
    assert!(changes.is_empty());

    let next = open_change_ok(
        &later_router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT_OTHER,
            &[HOST_A_CHILD_WEB_PUBLIC_ID],
            None,
            None,
        ),
    )
    .await;
    assert_eq!(next.state, ChangeState::Open);
}

#[tokio::test]
async fn renew_reuses_stored_lease_and_accepts_explicit_lease() {
    let context = build_context();
    let change = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT,
            &[HOST_A_CHILD_DB_PUBLIC_ID],
            Some(CHANGE_CUSTOM_LEASE_SECONDS),
            None,
        ),
    )
    .await;
    let later_router = build_router_at(context.store.clone(), T_CHANGE_RENEW_SECONDS);

    let response = post_change_action(
        &later_router,
        &context.write_token,
        CHANGE_RENEW_PATH,
        &change.id,
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let renewed: Change = serde_json::from_slice(&body).expect("change JSON");
    assert_eq!(renewed.lease_seconds, CHANGE_CUSTOM_LEASE_SECONDS);
    assert_eq!(
        renewed.expires_at,
        build_test_timestamp(T_CHANGE_RENEW_SECONDS + i64::from(CHANGE_CUSTOM_LEASE_SECONDS))
    );

    let response = post_change_action(
        &later_router,
        &context.write_token,
        CHANGE_RENEW_PATH,
        &change.id,
        Some(serialize_request(&ChangeRenewRequest {
            lease_seconds: Some(CHANGE_RENEWED_LEASE_SECONDS),
        })),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let renewed: Change = serde_json::from_slice(&body).expect("change JSON");
    assert_eq!(renewed.lease_seconds, CHANGE_RENEWED_LEASE_SECONDS);
    assert_eq!(
        renewed.expires_at,
        build_test_timestamp(T_CHANGE_RENEW_SECONDS + i64::from(CHANGE_RENEWED_LEASE_SECONDS))
    );
}

#[tokio::test]
async fn renew_expired_change_returns_not_open() {
    let context = build_context();
    let change = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT,
            &[HOST_A_CHILD_DB_PUBLIC_ID],
            Some(CHANGE_SHORT_LEASE_SECONDS),
            None,
        ),
    )
    .await;
    let later_router = build_router_at(context.store.clone(), T_CHANGE_EXPIRED_SECONDS);

    let response = post_change_action(
        &later_router,
        &context.write_token,
        CHANGE_RENEW_PATH,
        &change.id,
        None,
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(problem.code, PROBLEM_CODE_CHANGE_NOT_OPEN);
}

#[tokio::test]
async fn vanished_node_touch_returns_not_found_by_public_and_internal_id() {
    let internal_id = build_node_id(
        &build_test_reporter_id(TEST_MACHINE_ID),
        Some(HOST_A_CHILD_DB_KEY),
    )
    .0;
    for touch in [HOST_A_CHILD_DB_PUBLIC_ID.to_owned(), internal_id] {
        let context = build_context();
        let opened = open_change_ok(
            &context.router,
            &context.write_token,
            &build_open_request(CHANGE_INTENT, &[touch.as_str()], None, None),
        )
        .await;
        replace_host_report_without_database(&context.store, FIXED_NOW_SECONDS);

        let stored = fetch_change(&context.router, &context.read_token, &opened.id).await;
        assert_eq!(stored.state, ChangeState::Open);
        assert_eq!(stored.touches[0].text, touch);

        let response = send_api_request(
            context.router.clone(),
            Method::POST,
            CHANGES_PATH,
            Some(&context.write_token),
            Some(serialize_request(&build_open_request(
                CHANGE_INTENT_OTHER,
                &[touch.as_str()],
                None,
                None,
            ))),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{touch}");
        assert_eq!(problem.code, PROBLEM_CODE_CHANGE_TOUCH_NOT_FOUND, "{touch}");
        assert!(problem.detail.contains(&touch), "{touch}");

        let (_, changes) = fetch_changes(&context.router, &context.read_token).await;
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].id, opened.id);
    }
}

#[tokio::test]
async fn ambiguous_touch_returns_conflict_with_candidates() {
    let context = build_context_with_reports_at(&DUPLICATE_REPORT_FIXTURES, FIXED_NOW_SECONDS);
    let response = send_api_request(
        context.router.clone(),
        Method::POST,
        CHANGES_PATH,
        Some(&context.write_token),
        Some(serialize_request(&build_open_request(
            CHANGE_INTENT,
            &[HOST_DUP_PUBLIC_ID],
            None,
            None,
        ))),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(problem.code, PROBLEM_CODE_CHANGE_TOUCH_AMBIGUOUS);
    assert!(problem.detail.contains(HOST_DUP_PUBLIC_ID));
    let mut expected = vec![
        build_test_reporter_id(TEST_MACHINE_ID).0,
        build_test_reporter_id(TEST_OTHER_MACHINE_ID).0,
    ];
    expected.sort();
    assert_eq!(problem.candidates, expected);
}

#[tokio::test]
async fn scopes_allow_hierarchy_and_reject_other_write_tokens() {
    let context = build_context();
    let request = build_open_request(CHANGE_INTENT, &[HOST_A_CHILD_DB_PUBLIC_ID], None, None);

    let response = send_api_request(
        context.router.clone(),
        Method::POST,
        CHANGES_PATH,
        Some(&context.read_token),
        Some(serialize_request(&request)),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(problem.code, PROBLEM_CODE_FORBIDDEN);

    let (_, changes) = fetch_changes(&context.router, &context.write_token).await;
    assert!(changes.is_empty());

    let opened = open_change_ok(&context.router, &context.write_token, &request).await;
    for template in [CHANGE_RENEW_PATH, CHANGE_CLOSE_PATH, CHANGE_ABANDON_PATH] {
        let response = post_change_action(
            &context.router,
            &context.other_write_token,
            template,
            &opened.id,
            None,
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{template}");
        assert_eq!(problem.code, PROBLEM_CODE_FORBIDDEN, "{template}");
    }

    let response = post_change_action(
        &context.router,
        &context.admin_token,
        CHANGE_CLOSE_PATH,
        &opened.id,
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let closed: Change = serde_json::from_slice(&body).expect("change JSON");
    assert_eq!(closed.state, ChangeState::Closed);

    let admin_change = open_change_ok(
        &context.router,
        &context.admin_token,
        &build_open_request(
            CHANGE_INTENT_OTHER,
            &[HOST_A_CHILD_VM_PUBLIC_ID],
            None,
            None,
        ),
    )
    .await;
    assert_eq!(admin_change.state, ChangeState::Open);
}

#[tokio::test]
async fn owner_renews_closes_and_abandons_open_changes() {
    let context = build_context();
    let first = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(CHANGE_INTENT, &[HOST_A_CHILD_DB_PUBLIC_ID], None, None),
    )
    .await;

    let response = post_change_action(
        &context.router,
        &context.write_token,
        CHANGE_RENEW_PATH,
        &first.id,
        Some(serialize_request(&ChangeRenewRequest {
            lease_seconds: Some(CHANGE_RENEWED_LEASE_SECONDS),
        })),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let renewed = assert_plain_change_body(&body);
    assert_eq!(renewed.lease_seconds, CHANGE_RENEWED_LEASE_SECONDS);

    let response = post_change_action(
        &context.router,
        &context.write_token,
        CHANGE_CLOSE_PATH,
        &first.id,
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let closed = assert_plain_change_body(&body);
    assert_eq!(closed.state, ChangeState::Closed);
    assert_eq!(
        closed.closed_at,
        Some(build_test_timestamp(FIXED_NOW_SECONDS))
    );

    for template in [CHANGE_RENEW_PATH, CHANGE_CLOSE_PATH, CHANGE_ABANDON_PATH] {
        let response = post_change_action(
            &context.router,
            &context.write_token,
            template,
            &first.id,
            None,
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::CONFLICT, "{template}");
        assert_eq!(problem.code, PROBLEM_CODE_CHANGE_NOT_OPEN, "{template}");
    }

    let second = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT_OTHER,
            &[HOST_A_CHILD_VM_PUBLIC_ID],
            None,
            None,
        ),
    )
    .await;
    let response = post_change_action(
        &context.router,
        &context.write_token,
        CHANGE_ABANDON_PATH,
        &second.id,
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let abandoned = assert_plain_change_body(&body);
    assert_eq!(abandoned.state, ChangeState::Abandoned);
    assert_eq!(
        abandoned.closed_at,
        Some(build_test_timestamp(FIXED_NOW_SECONDS))
    );
}

#[tokio::test]
async fn missing_change_returns_not_found() {
    let context = build_context();
    let uri = build_change_uri(CHANGE_PATH, MISSING_CHANGE_ID);
    let response = send_api_request(
        context.router.clone(),
        Method::GET,
        &uri,
        Some(&context.read_token),
        None,
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(problem.code, PROBLEM_CODE_CHANGE_NOT_FOUND);

    for template in [CHANGE_RENEW_PATH, CHANGE_CLOSE_PATH, CHANGE_ABANDON_PATH] {
        let response = post_change_action(
            &context.router,
            &context.write_token,
            template,
            MISSING_CHANGE_ID,
            None,
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{template}");
        assert_eq!(problem.code, PROBLEM_CODE_CHANGE_NOT_FOUND, "{template}");
    }
}

#[tokio::test]
async fn open_rejects_empty_touches_and_blank_intent_or_actor() {
    let context = build_context();
    let cases = [
        (
            build_open_request(CHANGE_INTENT, &[], None, None),
            PROBLEM_DETAIL_CHANGE_TOUCHES_EMPTY,
        ),
        (
            build_open_request(CHANGE_BLANK_TEXT, &[HOST_A_CHILD_DB_PUBLIC_ID], None, None),
            PROBLEM_DETAIL_CHANGE_INTENT_EMPTY,
        ),
        (
            build_open_request_with_actor(
                CHANGE_BLANK_TEXT,
                CHANGE_INTENT,
                &[HOST_A_CHILD_DB_PUBLIC_ID],
            ),
            PROBLEM_DETAIL_CHANGE_ACTOR_EMPTY,
        ),
    ];
    for (request, expected_detail) in cases {
        let response = send_api_request(
            context.router.clone(),
            Method::POST,
            CHANGES_PATH,
            Some(&context.write_token),
            Some(serialize_request(&request)),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{expected_detail}");
        assert_eq!(
            problem.code, PROBLEM_CODE_INVALID_REQUEST,
            "{expected_detail}"
        );
        assert_eq!(problem.detail, expected_detail);
    }
    let (_, changes) = fetch_changes(&context.router, &context.read_token).await;
    assert!(changes.is_empty());
}

#[tokio::test]
async fn open_rejects_blank_override_reason_with_and_without_conflict() {
    let context = build_context();
    for reason in [CHANGE_EMPTY_TEXT, CHANGE_BLANK_TEXT] {
        let response = send_api_request(
            context.router.clone(),
            Method::POST,
            CHANGES_PATH,
            Some(&context.write_token),
            Some(serialize_request(&build_open_request(
                CHANGE_INTENT,
                &[HOST_A_CHILD_DB_PUBLIC_ID],
                None,
                Some(reason),
            ))),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{reason:?}");
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST, "{reason:?}");
        assert_eq!(problem.detail, PROBLEM_DETAIL_CHANGE_OVERRIDE_REASON_EMPTY);
    }
    let (_, changes) = fetch_changes(&context.router, &context.read_token).await;
    assert!(changes.is_empty());

    let first = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(CHANGE_INTENT, &[HOST_A_CHILD_DB_PUBLIC_ID], None, None),
    )
    .await;
    let response = send_api_request(
        context.router.clone(),
        Method::POST,
        CHANGES_PATH,
        Some(&context.write_token),
        Some(serialize_request(&build_open_request(
            CHANGE_INTENT_OTHER,
            &[HOST_A_CHILD_WEB_PUBLIC_ID],
            None,
            Some(CHANGE_BLANK_TEXT),
        ))),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
    assert_eq!(problem.detail, PROBLEM_DETAIL_CHANGE_OVERRIDE_REASON_EMPTY);
    let (_, changes) = fetch_changes(&context.router, &context.read_token).await;
    assert_eq!(changes.len(), 1);

    let second = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT_OTHER,
            &[HOST_A_CHILD_WEB_PUBLIC_ID],
            None,
            Some(CHANGE_OVERRIDE_REASON),
        ),
    )
    .await;
    assert_eq!(
        second.override_reason.as_deref(),
        Some(CHANGE_OVERRIDE_REASON)
    );
    assert_eq!(second.overrides, vec![first.id.clone()]);
}

#[tokio::test]
async fn non_owner_closing_closed_change_returns_forbidden() {
    let context = build_context();
    let change = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(CHANGE_INTENT, &[HOST_A_CHILD_DB_PUBLIC_ID], None, None),
    )
    .await;
    let response = post_change_action(
        &context.router,
        &context.write_token,
        CHANGE_CLOSE_PATH,
        &change.id,
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let closed: Change = serde_json::from_slice(&body).expect("change JSON");
    assert_eq!(closed.state, ChangeState::Closed);

    for template in [CHANGE_RENEW_PATH, CHANGE_CLOSE_PATH, CHANGE_ABANDON_PATH] {
        let response = post_change_action(
            &context.router,
            &context.other_write_token,
            template,
            &change.id,
            None,
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{template}");
        assert_eq!(problem.code, PROBLEM_CODE_FORBIDDEN, "{template}");
    }
}

#[tokio::test]
async fn invalid_lease_returns_bad_request() {
    let context = build_context();
    for invalid_lease in [0, DEFAULT_MAX_CHANGE_LEASE_SECONDS + 1] {
        let response = send_api_request(
            context.router.clone(),
            Method::POST,
            CHANGES_PATH,
            Some(&context.write_token),
            Some(serialize_request(&build_open_request(
                CHANGE_INTENT,
                &[HOST_A_CHILD_DB_PUBLIC_ID],
                Some(invalid_lease),
                None,
            ))),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{invalid_lease}");
        assert_eq!(
            problem.code, PROBLEM_CODE_CHANGE_INVALID_LEASE,
            "{invalid_lease}"
        );
    }

    let change = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT,
            &[HOST_A_CHILD_DB_PUBLIC_ID],
            Some(DEFAULT_MAX_CHANGE_LEASE_SECONDS),
            None,
        ),
    )
    .await;
    for invalid_lease in [0, DEFAULT_MAX_CHANGE_LEASE_SECONDS + 1] {
        let response = post_change_action(
            &context.router,
            &context.write_token,
            CHANGE_RENEW_PATH,
            &change.id,
            Some(serialize_request(&ChangeRenewRequest {
                lease_seconds: Some(invalid_lease),
            })),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{invalid_lease}");
        assert_eq!(
            problem.code, PROBLEM_CODE_CHANGE_INVALID_LEASE,
            "{invalid_lease}"
        );
    }
}

#[tokio::test]
async fn list_changes_returns_etag_not_modified_and_changes_on_mutations() {
    let context = build_context();
    let (empty_etag, empty_changes) = fetch_changes(&context.router, &context.read_token).await;
    assert!(empty_changes.is_empty());
    assert!(empty_etag.starts_with(ENTITY_TAG_QUOTE));

    for if_none_match in build_matching_if_none_match_values(&empty_etag) {
        let response = send_api_request_with_header(
            context.router.clone(),
            Method::GET,
            CHANGES_PATH,
            Some(&context.read_token),
            IF_NONE_MATCH,
            &if_none_match,
        )
        .await;
        let (status, headers, body) = read_response(response).await;
        assert_eq!(status, StatusCode::NOT_MODIFIED, "{if_none_match}");
        assert!(body.is_empty(), "{if_none_match}");
        assert_eq!(
            headers.get(ETAG).and_then(|value| value.to_str().ok()),
            Some(empty_etag.as_str()),
            "{if_none_match}"
        );
    }

    let response = send_api_request_with_header(
        context.router.clone(),
        Method::GET,
        CHANGES_PATH,
        Some(&context.read_token),
        IF_NONE_MATCH,
        UNRELATED_ENTITY_TAG,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.is_empty());

    let change = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT,
            &[HOST_A_CHILD_DB_PUBLIC_ID],
            Some(CHANGE_SHORT_LEASE_SECONDS),
            None,
        ),
    )
    .await;
    let (open_etag, open_changes) = fetch_changes(&context.router, &context.read_token).await;
    assert_ne!(open_etag, empty_etag);
    assert_eq!(open_changes.len(), 1);

    let response = post_change_action(
        &context.router,
        &context.write_token,
        CHANGE_CLOSE_PATH,
        &change.id,
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let closed: Change = serde_json::from_slice(&body).expect("change JSON");
    assert_eq!(closed.state, ChangeState::Closed);
    let (closed_etag, closed_changes) = fetch_changes(&context.router, &context.read_token).await;
    assert_ne!(closed_etag, open_etag);
    assert!(closed_changes.is_empty());

    let second = open_change_ok(
        &context.router,
        &context.write_token,
        &build_open_request(
            CHANGE_INTENT_OTHER,
            &[HOST_A_CHILD_VM_PUBLIC_ID],
            Some(CHANGE_SHORT_LEASE_SECONDS),
            None,
        ),
    )
    .await;
    let (expiring_etag, _) = fetch_changes(&context.router, &context.read_token).await;
    assert_ne!(expiring_etag, closed_etag);

    let later_router = build_router_at(context.store.clone(), T_CHANGE_EXPIRED_SECONDS);
    let stored = fetch_change(&later_router, &context.read_token, &second.id).await;
    assert_eq!(stored.state, ChangeState::Abandoned);
    let (expired_etag, expired_changes) = fetch_changes(&later_router, &context.read_token).await;
    assert_ne!(expired_etag, expiring_etag);
    assert!(expired_changes.is_empty());
}

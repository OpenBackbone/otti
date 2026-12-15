//! Token, join-token and join endpoints, scopes and problem errors.

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, StatusCode};
use common::constant::*;
use common::{
    build_test_config, build_test_state_with_store, build_test_timestamp, parse_json_fixture,
    read_problem_response, read_response, send_api_request, serialize_request,
};
use otti_api::constant::{
    PROBLEM_CODE_FORBIDDEN, PROBLEM_CODE_INVALID_REQUEST, PROBLEM_CODE_JOIN_TOKEN_INVALID,
    PROBLEM_CODE_NOT_FOUND, PROBLEM_CODE_UNAUTHORIZED, TOKEN_PREFIX,
};
use otti_api::{
    JoinRequest, JoinResponse, JoinTokenCreateRequest, ReporterId, TokenCreateRequest,
    TokenCreateResponse, TokenScope, TokenSummary, derive_node_identity,
};
use otti_core::store::{NewToken, Store, StoreError, TokenRejection};
use otti_core::token::parse_presented_token;
use otti_server::build_router;
use otti_server::config::ServerConfig;
use otti_server::constant::{
    AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_SEPARATOR, WWW_AUTHENTICATE_BEARER,
};
use otti_server::constant::{
    DEFAULT_JOIN_TOKEN_TTL_SECONDS, JOIN_PATH, JOIN_TOKENS_PATH, TOKENS_PATH,
};
use otti_server::state::AppState;
use tower::ServiceExt;

fn build_config() -> ServerConfig {
    build_test_config(PathBuf::from(TEST_STATE_DIRECTORY))
}

fn build_state_with_admin(now_seconds: i64) -> (AppState, String) {
    let store = Arc::new(Store::open_in_memory().expect("open in-memory store"));
    let now = build_test_timestamp(now_seconds);
    let admin = store
        .create_token(
            &NewToken {
                scope: TokenScope::Admin,
                reporter_id: None,
                expires_at: None,
            },
            now,
        )
        .expect("create admin token");
    let state = build_test_state_with_store(store, build_config(), now_seconds);
    (state, admin.token)
}

fn build_identity_hash(machine_id: &[u8]) -> String {
    derive_node_identity(machine_id).expect("derive node identity")
}

fn build_join_token_request() -> JoinTokenCreateRequest {
    JoinTokenCreateRequest {
        ttl_seconds: Some(TEST_JOIN_TOKEN_TTL_SECONDS),
    }
}

fn build_join_request(identity_hash: &str) -> JoinRequest {
    JoinRequest {
        identity_hash: identity_hash.to_owned(),
    }
}

fn build_collect_token_request(reporter_id: &str) -> TokenCreateRequest {
    TokenCreateRequest {
        scope: TokenScope::Collect,
        reporter_id: Some(ReporterId(reporter_id.to_owned())),
        ttl_seconds: None,
    }
}

#[tokio::test]
async fn request_without_token_is_unauthorized() {
    let (state, _) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let response = send_api_request(router, Method::GET, TOKENS_PATH, None, None).await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
}

#[tokio::test]
async fn request_with_bad_token_is_unauthorized() {
    let (state, _) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let response =
        send_api_request(router, Method::GET, TOKENS_PATH, Some(UNKNOWN_TOKEN), None).await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
}

#[tokio::test]
async fn request_with_non_admin_token_is_forbidden() {
    let (state, _) = build_state_with_admin(FIXED_NOW_SECONDS);
    let read_token = state
        .store
        .create_token(
            &NewToken {
                scope: TokenScope::Read,
                reporter_id: None,
                expires_at: None,
            },
            build_test_timestamp(FIXED_NOW_SECONDS),
        )
        .expect("create read token")
        .token;
    let router = build_router(state);
    let response =
        send_api_request(router, Method::GET, TOKENS_PATH, Some(&read_token), None).await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(problem.code, PROBLEM_CODE_FORBIDDEN);
}

#[tokio::test]
async fn admin_creates_lists_and_revokes_tokens() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state.clone());

    let response = send_api_request(
        router.clone(),
        Method::POST,
        TOKENS_PATH,
        Some(&admin_token),
        Some(parse_json_fixture(TOKEN_CREATE_READ_JSON)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let created: TokenCreateResponse = serde_json::from_slice(&body).expect("created token JSON");
    assert!(created.token.starts_with(TOKEN_PREFIX));
    assert_eq!(created.summary.scope, TokenScope::Read);
    assert_eq!(created.summary.reporter_id, None);

    let response = send_api_request(
        router.clone(),
        Method::GET,
        TOKENS_PATH,
        Some(&admin_token),
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let listed: Vec<TokenSummary> = serde_json::from_slice(&body).expect("token list JSON");
    assert_eq!(listed.len(), 2);
    assert!(!String::from_utf8_lossy(&body).contains(&created.token));
    assert!(!String::from_utf8_lossy(&body).contains("secret_hash"));

    let revoke_uri = format!("{TOKENS_PATH}/{}", created.summary.id);
    let response = send_api_request(
        router.clone(),
        Method::DELETE,
        &revoke_uri,
        Some(&admin_token),
        None,
    )
    .await;
    let (status, _, _) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let response = send_api_request(
        router.clone(),
        Method::GET,
        TOKENS_PATH,
        Some(&admin_token),
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let listed: Vec<TokenSummary> = serde_json::from_slice(&body).unwrap();
    let revoked = listed
        .iter()
        .find(|token| token.id == created.summary.id)
        .expect("created token listed");
    assert!(revoked.revoked_at.is_some());

    let response = send_api_request(
        router.clone(),
        Method::GET,
        TOKENS_PATH,
        Some(&created.token),
        None,
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);

    let unknown_uri = format!("{TOKENS_PATH}/{UNKNOWN_TOKEN_ID}");
    let response = send_api_request(
        router,
        Method::DELETE,
        &unknown_uri,
        Some(&admin_token),
        None,
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(problem.code, PROBLEM_CODE_NOT_FOUND);
}

#[tokio::test]
async fn token_creation_validates_scope_and_reporter() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let identity_hash = build_identity_hash(TEST_MACHINE_ID);

    let invalid_requests = [
        TokenCreateRequest {
            scope: TokenScope::Collect,
            reporter_id: None,
            ttl_seconds: None,
        },
        TokenCreateRequest {
            scope: TokenScope::Read,
            reporter_id: Some(ReporterId(identity_hash.clone())),
            ttl_seconds: None,
        },
        TokenCreateRequest {
            scope: TokenScope::Join,
            reporter_id: None,
            ttl_seconds: None,
        },
        TokenCreateRequest {
            scope: TokenScope::Read,
            reporter_id: None,
            ttl_seconds: Some(0),
        },
    ];
    for request in invalid_requests {
        let response = send_api_request(
            router.clone(),
            Method::POST,
            TOKENS_PATH,
            Some(&admin_token),
            Some(serialize_request(&request)),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
    }

    let response = send_api_request(
        router,
        Method::POST,
        TOKENS_PATH,
        Some(&admin_token),
        Some(serialize_request(&build_collect_token_request(
            &identity_hash,
        ))),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let created: TokenCreateResponse = serde_json::from_slice(&body).unwrap();
    assert_eq!(created.summary.scope, TokenScope::Collect);
    assert_eq!(created.summary.reporter_id.unwrap().0, identity_hash);
}

#[tokio::test]
async fn join_token_creation_defaults_to_fifteen_minutes() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let response = send_api_request(
        router,
        Method::POST,
        JOIN_TOKENS_PATH,
        Some(&admin_token),
        Some(parse_json_fixture(JOIN_TOKEN_CREATE_DEFAULT_JSON)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let created: TokenCreateResponse = serde_json::from_slice(&body).unwrap();
    assert_eq!(created.summary.scope, TokenScope::Join);
    assert_eq!(
        created.summary.expires_at.unwrap().0,
        time::OffsetDateTime::from_unix_timestamp(
            FIXED_NOW_SECONDS + DEFAULT_JOIN_TOKEN_TTL_SECONDS as i64
        )
        .unwrap()
    );
}

#[tokio::test]
async fn join_token_exchange_is_single_use() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state.clone());
    let identity_hash = build_identity_hash(TEST_MACHINE_ID);

    let response = send_api_request(
        router.clone(),
        Method::POST,
        JOIN_TOKENS_PATH,
        Some(&admin_token),
        Some(serialize_request(&build_join_token_request())),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let join_token: TokenCreateResponse = serde_json::from_slice(&body).unwrap();

    let response = send_api_request(
        router.clone(),
        Method::POST,
        JOIN_PATH,
        Some(&join_token.token),
        Some(serialize_request(&build_join_request(&identity_hash))),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let joined: JoinResponse = serde_json::from_slice(&body).unwrap();
    assert_eq!(joined.reporter_id.0, identity_hash);
    assert!(joined.token.starts_with(TOKEN_PREFIX));
    let authentication = state
        .store
        .authenticate_token(&joined.token, build_test_timestamp(FIXED_NOW_SECONDS))
        .expect("collect token authenticates");
    assert_eq!(authentication.scope, TokenScope::Collect);
    assert_eq!(authentication.reporter_id.unwrap().0, identity_hash);

    let response = send_api_request(
        router.clone(),
        Method::POST,
        JOIN_PATH,
        Some(&join_token.token),
        Some(serialize_request(&build_join_request(&identity_hash))),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_JOIN_TOKEN_INVALID);

    let response = send_api_request(
        router,
        Method::POST,
        JOIN_PATH,
        Some(&admin_token),
        Some(serialize_request(&build_join_request(&identity_hash))),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_JOIN_TOKEN_INVALID);
}

#[tokio::test]
async fn expired_join_token_is_rejected() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state.clone());
    let identity_hash = build_identity_hash(TEST_MACHINE_ID);

    let response = send_api_request(
        router,
        Method::POST,
        JOIN_TOKENS_PATH,
        Some(&admin_token),
        Some(serialize_request(&build_join_token_request())),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let join_token: TokenCreateResponse = serde_json::from_slice(&body).unwrap();

    let later_state = build_test_state_with_store(
        state.store.clone(),
        build_config(),
        AFTER_JOIN_TOKEN_EXPIRY_SECONDS,
    );
    let later_router = build_router(later_state);
    let response = send_api_request(
        later_router,
        Method::POST,
        JOIN_PATH,
        Some(&join_token.token),
        Some(serialize_request(&build_join_request(&identity_hash))),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_JOIN_TOKEN_INVALID);
}

#[tokio::test]
async fn rejoin_revokes_previous_collect_token() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state.clone());
    let identity_hash = build_identity_hash(TEST_MACHINE_ID);
    let other_identity_hash = build_identity_hash(TEST_OTHER_MACHINE_ID);
    let now = build_test_timestamp(FIXED_NOW_SECONDS);

    let mut join_tokens = Vec::new();
    for _ in 0..3 {
        let response = send_api_request(
            router.clone(),
            Method::POST,
            JOIN_TOKENS_PATH,
            Some(&admin_token),
            Some(serialize_request(&build_join_token_request())),
        )
        .await;
        let (status, _, body) = read_response(response).await;
        assert_eq!(status, StatusCode::CREATED);
        join_tokens.push(serde_json::from_slice::<TokenCreateResponse>(&body).unwrap());
    }

    let mut collect_tokens = Vec::new();
    for (join_token, hash) in [
        (&join_tokens[0], &identity_hash),
        (&join_tokens[1], &other_identity_hash),
        (&join_tokens[2], &identity_hash),
    ] {
        let response = send_api_request(
            router.clone(),
            Method::POST,
            JOIN_PATH,
            Some(&join_token.token),
            Some(serialize_request(&build_join_request(hash))),
        )
        .await;
        let (status, _, body) = read_response(response).await;
        assert_eq!(status, StatusCode::OK);
        collect_tokens.push(serde_json::from_slice::<JoinResponse>(&body).unwrap());
    }

    assert!(matches!(
        state
            .store
            .authenticate_token(&collect_tokens[0].token, now),
        Err(StoreError::TokenRejected(TokenRejection::Revoked))
    ));
    let other = state
        .store
        .authenticate_token(&collect_tokens[1].token, now)
        .expect("other reporter token stays valid");
    assert_eq!(other.reporter_id.unwrap().0, other_identity_hash);
    let latest = state
        .store
        .authenticate_token(&collect_tokens[2].token, now)
        .expect("latest token is valid");
    assert_eq!(latest.reporter_id.unwrap().0, identity_hash);
}

#[tokio::test]
async fn join_token_creation_accepts_empty_body() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let response = send_api_request(
        router,
        Method::POST,
        JOIN_TOKENS_PATH,
        Some(&admin_token),
        None,
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let created: TokenCreateResponse = serde_json::from_slice(&body).unwrap();
    assert_eq!(created.summary.scope, TokenScope::Join);
    assert_eq!(
        created.summary.expires_at.unwrap().0,
        time::OffsetDateTime::from_unix_timestamp(
            FIXED_NOW_SECONDS + DEFAULT_JOIN_TOKEN_TTL_SECONDS as i64
        )
        .unwrap()
    );
}

#[tokio::test]
async fn malformed_and_unknown_json_bodies_return_invalid_request() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);

    let valid_fixtures = [
        (TOKENS_PATH, TOKEN_CREATE_UNKNOWN_FIELD_JSON),
        (JOIN_TOKENS_PATH, JOIN_TOKEN_CREATE_UNKNOWN_FIELD_JSON),
    ];
    for (path, fixture) in valid_fixtures {
        let response = send_api_request(
            router.clone(),
            Method::POST,
            path,
            Some(&admin_token),
            Some(parse_json_fixture(fixture)),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
    }

    for (path, raw_body) in [
        (TOKENS_PATH, TOKEN_CREATE_MALFORMED_JSON),
        (JOIN_TOKENS_PATH, TOKEN_CREATE_MALFORMED_JSON),
    ] {
        let request = axum::http::Request::builder()
            .method(Method::POST)
            .uri(path)
            .header(
                axum::http::header::AUTHORIZATION,
                format!(
                    "{AUTHORIZATION_BEARER_SCHEME}{AUTHORIZATION_HEADER_SEPARATOR}{admin_token}"
                ),
            )
            .header(axum::http::header::CONTENT_TYPE, JSON_CONTENT_TYPE)
            .body(Body::from(raw_body))
            .expect("valid request");
        let response = router
            .clone()
            .oneshot(request)
            .await
            .expect("router response");
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
    }
}

#[tokio::test]
async fn oversized_json_body_keeps_payload_too_large() {
    let store = Arc::new(Store::open_in_memory().expect("open in-memory store"));
    let now = build_test_timestamp(FIXED_NOW_SECONDS);
    let admin = store
        .create_token(
            &NewToken {
                scope: TokenScope::Admin,
                reporter_id: None,
                expires_at: None,
            },
            now,
        )
        .expect("create admin token");
    let mut config = build_config();
    config.max_request_body_bytes = TINY_MAX_REQUEST_BODY_BYTES;
    let state = build_test_state_with_store(store, config, FIXED_NOW_SECONDS);
    let router = build_router(state);
    let response = send_api_request(
        router,
        Method::POST,
        TOKENS_PATH,
        Some(&admin.token),
        Some(serde_json::from_str(TOKEN_CREATE_UNKNOWN_FIELD_JSON).unwrap()),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        problem.code,
        otti_api::constant::PROBLEM_CODE_PAYLOAD_TOO_LARGE
    );
}

async fn send_with_authorization_header(
    router: axum::Router,
    authorization: &str,
) -> axum::response::Response {
    let request = axum::http::Request::builder()
        .method(Method::GET)
        .uri(TOKENS_PATH)
        .header(axum::http::header::AUTHORIZATION, authorization)
        .body(Body::empty())
        .expect("valid request");
    router.oneshot(request).await.expect("router response")
}

#[tokio::test]
async fn join_token_is_forbidden_on_admin_routes() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let response = send_api_request(
        router.clone(),
        Method::POST,
        JOIN_TOKENS_PATH,
        Some(&admin_token),
        Some(serialize_request(&build_join_token_request())),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let join_token: TokenCreateResponse = serde_json::from_slice(&body).unwrap();

    let response = send_api_request(
        router,
        Method::GET,
        TOKENS_PATH,
        Some(&join_token.token),
        None,
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(problem.code, PROBLEM_CODE_FORBIDDEN);
}

#[tokio::test]
async fn collect_token_is_rejected_on_join() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let identity_hash = build_identity_hash(TEST_MACHINE_ID);
    let response = send_api_request(
        router.clone(),
        Method::POST,
        TOKENS_PATH,
        Some(&admin_token),
        Some(serialize_request(&build_collect_token_request(
            &identity_hash,
        ))),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let collect_token: TokenCreateResponse = serde_json::from_slice(&body).unwrap();

    let response = send_api_request(
        router,
        Method::POST,
        JOIN_PATH,
        Some(&collect_token.token),
        Some(serialize_request(&build_join_request(&identity_hash))),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_JOIN_TOKEN_INVALID);
}

#[tokio::test]
async fn revoked_join_token_is_rejected() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let identity_hash = build_identity_hash(TEST_MACHINE_ID);
    let response = send_api_request(
        router.clone(),
        Method::POST,
        JOIN_TOKENS_PATH,
        Some(&admin_token),
        Some(serialize_request(&build_join_token_request())),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let join_token: TokenCreateResponse = serde_json::from_slice(&body).unwrap();

    let revoke_uri = format!("{TOKENS_PATH}/{}", join_token.summary.id);
    let response = send_api_request(
        router.clone(),
        Method::DELETE,
        &revoke_uri,
        Some(&admin_token),
        None,
    )
    .await;
    let (status, _, _) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let response = send_api_request(
        router,
        Method::POST,
        JOIN_PATH,
        Some(&join_token.token),
        Some(serialize_request(&build_join_request(&identity_hash))),
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_JOIN_TOKEN_INVALID);
}

#[tokio::test]
async fn invalid_identity_hash_leaves_join_token_unconsumed() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let identity_hash = build_identity_hash(TEST_MACHINE_ID);
    let response = send_api_request(
        router.clone(),
        Method::POST,
        JOIN_TOKENS_PATH,
        Some(&admin_token),
        Some(serialize_request(&build_join_token_request())),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let join_token: TokenCreateResponse = serde_json::from_slice(&body).unwrap();

    for invalid_hash in [SHORT_IDENTITY_HASH.to_owned(), identity_hash.to_uppercase()] {
        let response = send_api_request(
            router.clone(),
            Method::POST,
            JOIN_PATH,
            Some(&join_token.token),
            Some(serialize_request(&build_join_request(&invalid_hash))),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
    }

    let response = send_api_request(
        router,
        Method::POST,
        JOIN_PATH,
        Some(&join_token.token),
        Some(serialize_request(&build_join_request(&identity_hash))),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let joined: JoinResponse = serde_json::from_slice(&body).unwrap();
    assert_eq!(joined.reporter_id.0, identity_hash);
}

#[tokio::test]
async fn invalid_collect_reporter_id_is_rejected() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let identity_hash = build_identity_hash(TEST_MACHINE_ID);
    for invalid_reporter_id in [SHORT_IDENTITY_HASH.to_owned(), identity_hash.to_uppercase()] {
        let response = send_api_request(
            router.clone(),
            Method::POST,
            TOKENS_PATH,
            Some(&admin_token),
            Some(serialize_request(&build_collect_token_request(
                &invalid_reporter_id,
            ))),
        )
        .await;
        let (status, problem) = read_problem_response(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
    }
}

#[tokio::test]
async fn authorization_scheme_is_case_insensitive() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let lower_scheme = format!(
        "{}{}{}",
        AUTHORIZATION_BEARER_SCHEME.to_lowercase(),
        AUTHORIZATION_HEADER_SEPARATOR,
        admin_token
    );
    let response = send_with_authorization_header(router, &lower_scheme).await;
    let (status, _, _) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn invalid_authorization_headers_are_unauthorized() {
    let (state, _) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    for authorization in [AUTHORIZATION_WITHOUT_BEARER, AUTHORIZATION_EMPTY_BEARER] {
        let response = send_with_authorization_header(router.clone(), authorization).await;
        let (status, headers, body) = read_response(response).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(
            headers
                .get(axum::http::header::WWW_AUTHENTICATE)
                .and_then(|value| value.to_str().ok()),
            Some(WWW_AUTHENTICATE_BEARER)
        );
        let problem: otti_api::Problem = serde_json::from_slice(&body).expect("problem JSON");
        assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
    }
}

#[tokio::test]
async fn admin_cannot_revoke_last_admin_token() {
    let (state, admin_token) = build_state_with_admin(FIXED_NOW_SECONDS);
    let router = build_router(state);
    let admin_id = parse_presented_token(&admin_token).unwrap().id;
    let revoke_uri = format!("{TOKENS_PATH}/{admin_id}");
    let response = send_api_request(
        router.clone(),
        Method::DELETE,
        &revoke_uri,
        Some(&admin_token),
        None,
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);

    let response = send_api_request(
        router.clone(),
        Method::POST,
        TOKENS_PATH,
        Some(&admin_token),
        Some(parse_json_fixture(TOKEN_CREATE_ADMIN_JSON)),
    )
    .await;
    let (status, _, body) = read_response(response).await;
    assert_eq!(status, StatusCode::CREATED);
    let second_admin: TokenCreateResponse = serde_json::from_slice(&body).unwrap();
    let response = send_api_request(
        router.clone(),
        Method::DELETE,
        &revoke_uri,
        Some(&admin_token),
        None,
    )
    .await;
    let (status, _, _) = read_response(response).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let second_uri = format!("{TOKENS_PATH}/{}", second_admin.summary.id);
    let response = send_api_request(
        router,
        Method::DELETE,
        &second_uri,
        Some(&second_admin.token),
        None,
    )
    .await;
    let (status, problem) = read_problem_response(response).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(problem.code, PROBLEM_CODE_INVALID_REQUEST);
}

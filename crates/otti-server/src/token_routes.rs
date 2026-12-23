//! Token, join-token and join endpoints.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use otti_api::constant::{NODE_IDENTITY_HEX_LENGTH, PROBLEM_CONTENT_TYPE};
use otti_api::{
    JoinRequest, JoinResponse, JoinTokenCreateRequest, Problem, ReporterId, Timestamp,
    TokenCreateRequest, TokenCreateResponse, TokenScope, TokenSummary,
};
use otti_core::store::{NewToken, StoreError};
use otti_shared::identity::is_lowercase_hex;

use crate::auth::{Caller, Scope};
use crate::blocking::run_store_operation;
use crate::constant::{
    DEFAULT_JOIN_TOKEN_TTL_SECONDS, PROBLEM_DETAIL_COLLECT_REQUIRES_REPORTER,
    PROBLEM_DETAIL_IDENTITY_HASH_INVALID, PROBLEM_DETAIL_JOIN_SCOPE_NOT_CREATABLE,
    PROBLEM_DETAIL_LAST_ADMIN_TOKEN, PROBLEM_DETAIL_REPORTER_ID_INVALID,
    PROBLEM_DETAIL_REPORTER_NOT_ALLOWED, PROBLEM_DETAIL_TTL_NOT_POSITIVE, PROBLEM_TITLE_FORBIDDEN,
    PROBLEM_TITLE_INTERNAL, PROBLEM_TITLE_INVALID_JOIN_TOKEN, PROBLEM_TITLE_INVALID_REQUEST,
    PROBLEM_TITLE_METHOD_NOT_ALLOWED, PROBLEM_TITLE_NOT_FOUND, PROBLEM_TITLE_PAYLOAD_TOO_LARGE,
    PROBLEM_TITLE_UNAUTHORIZED,
};
use crate::error::ServerError;
use crate::extract::{ApiJson, OptionalApiJson};
use crate::state::AppState;

fn add_seconds(now: Timestamp, seconds: u32) -> Timestamp {
    Timestamp(now.0 + time::Duration::seconds(i64::from(seconds)))
}

fn convert_to_join_error(error: ServerError) -> ServerError {
    match error {
        ServerError::Store(StoreError::TokenRejected(_)) => ServerError::InvalidJoinToken,
        other => other,
    }
}

fn convert_to_revoke_error(error: ServerError) -> ServerError {
    match error {
        ServerError::Store(StoreError::UnknownToken { .. }) => ServerError::TokenNotFound,
        ServerError::Store(StoreError::LastAdminToken) => {
            ServerError::InvalidRequest(PROBLEM_DETAIL_LAST_ADMIN_TOKEN)
        }
        other => other,
    }
}

fn validate_token_create_request(request: &TokenCreateRequest) -> Result<(), ServerError> {
    if request.ttl_seconds == Some(0) {
        return Err(ServerError::InvalidRequest(PROBLEM_DETAIL_TTL_NOT_POSITIVE));
    }
    match (request.scope, request.reporter_id.as_ref()) {
        (TokenScope::Join, _) => Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_JOIN_SCOPE_NOT_CREATABLE,
        )),
        (TokenScope::Collect, None) => Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_COLLECT_REQUIRES_REPORTER,
        )),
        (TokenScope::Collect, Some(reporter_id)) => {
            if is_lowercase_hex(&reporter_id.0, NODE_IDENTITY_HEX_LENGTH) {
                return Ok(());
            }
            Err(ServerError::InvalidRequest(
                PROBLEM_DETAIL_REPORTER_ID_INVALID,
            ))
        }
        (_, Some(_)) => Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_REPORTER_NOT_ALLOWED,
        )),
        (_, None) => Ok(()),
    }
}

/// Exchanges a single-use join token for a `collect` token bound to the
/// request's node identity hash.
// The `utoipa::path` macro needs a literal path; tests/openapi_auth.rs checks
// the document contains the path constant.
#[utoipa::path(
    post,
    path = "/v1/join",
    request_body = JoinRequest,
    responses(
        (status = 200, description = "Collect token bound to the joined reporter", body = JoinResponse),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_INVALID_JOIN_TOKEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn join(
    State(state): State<AppState>,
    caller: Caller,
    ApiJson(request): ApiJson<JoinRequest>,
) -> Result<Json<JoinResponse>, ServerError> {
    caller.require_join()?;
    if !is_lowercase_hex(&request.identity_hash, NODE_IDENTITY_HEX_LENGTH) {
        return Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_IDENTITY_HASH_INVALID,
        ));
    }
    let reporter_id = ReporterId(request.identity_hash);
    let exchange_reporter_id = reporter_id.clone();
    let join_token_id = caller.token_id;
    let now = state.get_now();
    let created = run_store_operation(state.store.clone(), move |store| {
        store.exchange_join_token(&join_token_id, &exchange_reporter_id, now)
    })
    .await
    .map_err(convert_to_join_error)?;
    Ok(Json(JoinResponse {
        token: created.token,
        reporter_id,
    }))
}

/// Creates a single-use join token; the default lifetime is 15 minutes.
#[utoipa::path(
    post,
    path = "/v1/join-tokens",
    request_body = JoinTokenCreateRequest,
    responses(
        (status = 201, description = "Single-use join token", body = TokenCreateResponse),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn create_join_token(
    State(state): State<AppState>,
    caller: Caller,
    OptionalApiJson(request): OptionalApiJson<JoinTokenCreateRequest>,
) -> Result<(StatusCode, Json<TokenCreateResponse>), ServerError> {
    caller.require_scope(&Scope::Admin)?;
    let ttl_seconds = request
        .and_then(|request| request.ttl_seconds)
        .unwrap_or(DEFAULT_JOIN_TOKEN_TTL_SECONDS);
    if ttl_seconds == 0 {
        return Err(ServerError::InvalidRequest(PROBLEM_DETAIL_TTL_NOT_POSITIVE));
    }
    let now = state.get_now();
    let new_token = NewToken {
        scope: TokenScope::Join,
        reporter_id: None,
        expires_at: Some(add_seconds(now, ttl_seconds)),
    };
    let created = run_store_operation(state.store.clone(), move |store| {
        store.create_token(&new_token, now)
    })
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(TokenCreateResponse {
            token: created.token,
            summary: created.summary,
        }),
    ))
}

/// Lists every token's metadata without secrets.
#[utoipa::path(
    get,
    path = "/v1/tokens",
    responses(
        (status = 200, description = "Token metadata without secrets", body = Vec<TokenSummary>),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn list_tokens(
    State(state): State<AppState>,
    caller: Caller,
) -> Result<Json<Vec<TokenSummary>>, ServerError> {
    caller.require_scope(&Scope::Admin)?;
    let tokens = run_store_operation(state.store.clone(), move |store| store.list_tokens()).await?;
    Ok(Json(tokens))
}

/// Creates a scoped token and returns its secret once.
#[utoipa::path(
    post,
    path = "/v1/tokens",
    request_body = TokenCreateRequest,
    responses(
        (status = 201, description = "Created token with its secret", body = TokenCreateResponse),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn create_token(
    State(state): State<AppState>,
    caller: Caller,
    ApiJson(request): ApiJson<TokenCreateRequest>,
) -> Result<(StatusCode, Json<TokenCreateResponse>), ServerError> {
    caller.require_scope(&Scope::Admin)?;
    validate_token_create_request(&request)?;
    let now = state.get_now();
    let expires_at = request
        .ttl_seconds
        .map(|ttl_seconds| add_seconds(now, ttl_seconds));
    let new_token = NewToken {
        scope: request.scope,
        reporter_id: request.reporter_id,
        expires_at,
    };
    let created = run_store_operation(state.store.clone(), move |store| {
        store.create_token(&new_token, now)
    })
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(TokenCreateResponse {
            token: created.token,
            summary: created.summary,
        }),
    ))
}

/// Revokes the token with the given ID.
#[utoipa::path(
    delete,
    path = "/v1/tokens/{id}",
    params(("id" = String, Path, description = "Token ID")),
    responses(
        (status = 204, description = "Token revoked"),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 404, description = PROBLEM_TITLE_NOT_FOUND, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn revoke_token(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<String>,
) -> Result<StatusCode, ServerError> {
    caller.require_scope(&Scope::Admin)?;
    let now = state.get_now();
    run_store_operation(state.store.clone(), move |store| {
        store.revoke_token(&id, now)
    })
    .await
    .map_err(convert_to_revoke_error)?;
    Ok(StatusCode::NO_CONTENT)
}

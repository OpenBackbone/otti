//! Coordination change endpoints: list, open, inspect, renew, close and
//! abandon.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use otti_api::constant::PROBLEM_CONTENT_TYPE;
use otti_api::{Change, ChangeOpenRequest, ChangeOpenResponse, ChangeRenewRequest, Problem};
use otti_core::revision::compute_change_revision;

use crate::auth::{Caller, Scope};
use crate::blocking::run_store_operation;
use crate::constant::{
    CHANGE_BAD_REQUEST_DESCRIPTION, CHANGE_OPEN_CONFLICT_DESCRIPTION,
    PROBLEM_TITLE_CHANGE_NOT_FOUND, PROBLEM_TITLE_CHANGE_NOT_OPEN,
    PROBLEM_TITLE_CHANGE_TOUCH_NOT_FOUND, PROBLEM_TITLE_FORBIDDEN, PROBLEM_TITLE_INTERNAL,
    PROBLEM_TITLE_METHOD_NOT_ALLOWED, PROBLEM_TITLE_PAYLOAD_TOO_LARGE, PROBLEM_TITLE_UNAUTHORIZED,
};
use crate::error::ServerError;
use crate::etag::{build_entity_tag, build_json_response_with_etag};
use crate::extract::{ApiJson, OptionalApiJson};
use crate::state::AppState;

/// Returns the effective-open changes with the change revision as a strong
/// `ETag`, or `304` when `If-None-Match` matches. Requires the read scope.
// `utoipa::path` needs a literal path; tests/openapi_changes.rs checks the
// document contains `constant::CHANGES_PATH`.
#[utoipa::path(
    get,
    path = "/v1/changes",
    responses(
        (status = 200, description = "Effective-open coordination changes", body = Vec<Change>,
            headers(("ETag" = String, description = "Strong entity tag of the changes revision"))),
        (status = 304, description = "Changes unchanged for the request's If-None-Match",
            headers(("ETag" = String, description = "Strong entity tag of the changes revision"))),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn list_changes(
    State(state): State<AppState>,
    caller: Caller,
    headers: HeaderMap,
) -> Result<Response, ServerError> {
    caller.require_scope(&Scope::Read)?;
    let now = state.get_now();
    let changes = run_store_operation(state.store.clone(), move |store| {
        store.list_open_changes(now)
    })
    .await?;
    let entity_tag = build_entity_tag(&compute_change_revision(&changes));
    Ok(build_json_response_with_etag(
        &headers,
        &entity_tag,
        changes,
    ))
}

/// Opens a coordination change after resolving its touches and checking
/// overlaps. Requires the write scope.
// `utoipa::path` needs a literal path; tests/openapi_changes.rs checks the
// document contains `constant::CHANGES_PATH`.
#[utoipa::path(
    post,
    path = "/v1/changes",
    request_body = ChangeOpenRequest,
    responses(
        (status = 201, description = "Opened coordination change with grouped blast radius", body = ChangeOpenResponse),
        (status = 400, description = CHANGE_BAD_REQUEST_DESCRIPTION, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 404, description = PROBLEM_TITLE_CHANGE_TOUCH_NOT_FOUND, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 409, description = CHANGE_OPEN_CONFLICT_DESCRIPTION, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn open_change(
    State(state): State<AppState>,
    caller: Caller,
    ApiJson(request): ApiJson<ChangeOpenRequest>,
) -> Result<(StatusCode, Json<ChangeOpenResponse>), ServerError> {
    caller.require_scope(&Scope::Write)?;
    let owner_token_id = caller.token_id;
    let now = state.get_now();
    let server_boot = state.server_boot;
    let response = run_store_operation(state.store.clone(), move |store| {
        store.open_change(&request, &owner_token_id, now, server_boot)
    })
    .await?;
    Ok((StatusCode::CREATED, Json(response)))
}

/// Returns one change with its effective state. Requires the read scope.
// `utoipa::path` needs a literal path; tests/openapi_changes.rs checks the
// document contains `constant::CHANGE_PATH`.
#[utoipa::path(
    get,
    path = "/v1/changes/{id}",
    params(("id" = String, Path, description = "Change ID")),
    responses(
        (status = 200, description = "Coordination change", body = Change),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 404, description = PROBLEM_TITLE_CHANGE_NOT_FOUND, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn get_change(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<String>,
) -> Result<Json<Change>, ServerError> {
    caller.require_scope(&Scope::Read)?;
    let now = state.get_now();
    let change =
        run_store_operation(state.store.clone(), move |store| store.get_change(&id, now)).await?;
    Ok(Json(change))
}

/// Renews an open change's lease for its owner token or an admin. Requires
/// the write scope.
// `utoipa::path` needs a literal path; tests/openapi_changes.rs checks the
// document contains `constant::CHANGE_RENEW_PATH`.
#[utoipa::path(
    post,
    path = "/v1/changes/{id}/renew",
    params(("id" = String, Path, description = "Change ID")),
    request_body = ChangeRenewRequest,
    responses(
        (status = 200, description = "Renewed coordination change", body = Change),
        (status = 400, description = CHANGE_BAD_REQUEST_DESCRIPTION, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 404, description = PROBLEM_TITLE_CHANGE_NOT_FOUND, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 409, description = PROBLEM_TITLE_CHANGE_NOT_OPEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn renew_change(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<String>,
    OptionalApiJson(request): OptionalApiJson<ChangeRenewRequest>,
) -> Result<Json<Change>, ServerError> {
    caller.require_scope(&Scope::Write)?;
    let is_admin = caller.scope == Scope::Admin;
    let caller_token_id = caller.token_id;
    let lease_seconds = request.and_then(|request| request.lease_seconds);
    let now = state.get_now();
    let change = run_store_operation(state.store.clone(), move |store| {
        store.renew_change(&id, &caller_token_id, is_admin, lease_seconds, now)
    })
    .await?;
    Ok(Json(change))
}

/// Closes an open change for its owner token or an admin. Requires the write
/// scope.
// `utoipa::path` needs a literal path; tests/openapi_changes.rs checks the
// document contains `constant::CHANGE_CLOSE_PATH`.
#[utoipa::path(
    post,
    path = "/v1/changes/{id}/close",
    params(("id" = String, Path, description = "Change ID")),
    responses(
        (status = 200, description = "Closed coordination change", body = Change),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 404, description = PROBLEM_TITLE_CHANGE_NOT_FOUND, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 409, description = PROBLEM_TITLE_CHANGE_NOT_OPEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn close_change(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<String>,
) -> Result<Json<Change>, ServerError> {
    caller.require_scope(&Scope::Write)?;
    let is_admin = caller.scope == Scope::Admin;
    let caller_token_id = caller.token_id;
    let now = state.get_now();
    let change = run_store_operation(state.store.clone(), move |store| {
        store.close_change(&id, &caller_token_id, is_admin, now)
    })
    .await?;
    Ok(Json(change))
}

/// Abandons an open change for its owner token or an admin. Requires the
/// write scope.
// `utoipa::path` needs a literal path; tests/openapi_changes.rs checks the
// document contains `constant::CHANGE_ABANDON_PATH`.
#[utoipa::path(
    post,
    path = "/v1/changes/{id}/abandon",
    params(("id" = String, Path, description = "Change ID")),
    responses(
        (status = 200, description = "Abandoned coordination change", body = Change),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 404, description = PROBLEM_TITLE_CHANGE_NOT_FOUND, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 409, description = PROBLEM_TITLE_CHANGE_NOT_OPEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn abandon_change(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<String>,
) -> Result<Json<Change>, ServerError> {
    caller.require_scope(&Scope::Write)?;
    let is_admin = caller.scope == Scope::Admin;
    let caller_token_id = caller.token_id;
    let now = state.get_now();
    let change = run_store_operation(state.store.clone(), move |store| {
        store.abandon_change(&id, &caller_token_id, is_admin, now)
    })
    .await?;
    Ok(Json(change))
}

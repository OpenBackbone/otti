//! Coordination change endpoints: list, open, inspect, renew, close and
//! abandon.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use otti_api::constant::PROBLEM_CONTENT_TYPE;
use otti_api::{Change, ChangeOpenRequest, ChangeRenewRequest, Problem};

use crate::auth::Caller;
use crate::constant::{
    CHANGE_BAD_REQUEST_DESCRIPTION, CHANGE_OPEN_CONFLICT_DESCRIPTION,
    PROBLEM_TITLE_CHANGE_NOT_FOUND, PROBLEM_TITLE_CHANGE_NOT_OPEN,
    PROBLEM_TITLE_CHANGE_TOUCH_NOT_FOUND, PROBLEM_TITLE_FORBIDDEN, PROBLEM_TITLE_INTERNAL,
    PROBLEM_TITLE_METHOD_NOT_ALLOWED, PROBLEM_TITLE_PAYLOAD_TOO_LARGE, PROBLEM_TITLE_UNAUTHORIZED,
};
use crate::error::ServerError;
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
    _state: State<AppState>,
    _caller: Caller,
    _headers: HeaderMap,
) -> Result<Response, ServerError> {
    todo!()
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
        (status = 201, description = "Opened coordination change", body = Change),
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
    _state: State<AppState>,
    _caller: Caller,
    ApiJson(_request): ApiJson<ChangeOpenRequest>,
) -> Result<(StatusCode, Json<Change>), ServerError> {
    todo!()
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
    _state: State<AppState>,
    _caller: Caller,
    Path(_id): Path<String>,
) -> Result<Json<Change>, ServerError> {
    todo!()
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
    _state: State<AppState>,
    _caller: Caller,
    Path(_id): Path<String>,
    OptionalApiJson(_request): OptionalApiJson<ChangeRenewRequest>,
) -> Result<Json<Change>, ServerError> {
    todo!()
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
    _state: State<AppState>,
    _caller: Caller,
    Path(_id): Path<String>,
) -> Result<Json<Change>, ServerError> {
    todo!()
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
    _state: State<AppState>,
    _caller: Caller,
    Path(_id): Path<String>,
) -> Result<Json<Change>, ServerError> {
    todo!()
}

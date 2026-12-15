//! Identity decision endpoints: links, unlinks and conflict resolution.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use otti_api::constant::PROBLEM_CONTENT_TYPE;
use otti_api::{ConflictResolveRequest, IdentityLinkRequest, Problem};

use crate::auth::Caller;
use crate::constant::{
    PROBLEM_TITLE_FORBIDDEN, PROBLEM_TITLE_INTERNAL, PROBLEM_TITLE_INVALID_REQUEST,
    PROBLEM_TITLE_METHOD_NOT_ALLOWED, PROBLEM_TITLE_PAYLOAD_TOO_LARGE, PROBLEM_TITLE_UNAUTHORIZED,
    PROBLEM_TITLE_UNKNOWN_INSTANCE,
};
use crate::error::ServerError;
use crate::extract::ApiJson;
use crate::state::AppState;

/// Records a confirmed identity link between a self-reporting node and a
/// host-side child.
// `utoipa::path` needs a literal path; tests/openapi_read.rs checks the
// document contains `constant::IDENTITY_LINKS_PATH`.
#[utoipa::path(
    post,
    path = "/v1/identity-links",
    request_body = IdentityLinkRequest,
    responses(
        (status = 204, description = "Identity link recorded"),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn create_identity_link(
    State(state): State<AppState>,
    caller: Caller,
    ApiJson(request): ApiJson<IdentityLinkRequest>,
) -> Result<StatusCode, ServerError> {
    let _ = (state, caller, request);
    todo!()
}

/// Removes the identity decision of the self-reporting node with reporter
/// `vm_reporter`.
// `utoipa::path` needs a literal path; tests/openapi_read.rs checks the
// document contains `constant::IDENTITY_LINK_DELETE_PATH`.
#[utoipa::path(
    delete,
    path = "/v1/identity-links/{vm_reporter}",
    params(("vm_reporter" = String, Path, description = "Reporter of the self-reporting node")),
    responses(
        (status = 204, description = "Identity link removed"),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn delete_identity_link(
    State(state): State<AppState>,
    caller: Caller,
    Path(vm_reporter): Path<String>,
) -> Result<StatusCode, ServerError> {
    let _ = (state, caller, vm_reporter);
    todo!()
}

/// Resolves a conflicted node lease by accepting `instance_id` as the
/// current instance.
// `utoipa::path` needs a literal path; tests/openapi_read.rs checks the
// document contains `constant::CONFLICT_RESOLVE_PATH`.
#[utoipa::path(
    post,
    path = "/v1/conflicts/resolve",
    request_body = ConflictResolveRequest,
    responses(
        (status = 204, description = "Conflict resolved"),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 409, description = PROBLEM_TITLE_UNKNOWN_INSTANCE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn resolve_conflict(
    State(state): State<AppState>,
    caller: Caller,
    ApiJson(request): ApiJson<ConflictResolveRequest>,
) -> Result<StatusCode, ServerError> {
    let _ = (state, caller, request);
    todo!()
}

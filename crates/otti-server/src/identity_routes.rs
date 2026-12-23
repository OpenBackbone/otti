//! Identity decision endpoints: links, unlinks and conflict resolution.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use otti_api::constant::{NODE_IDENTITY_HEX_LENGTH, PROBLEM_CONTENT_TYPE};
use otti_api::{ConflictResolveRequest, IdentityLinkRequest, Problem, ReporterId};
use otti_core::store::StoreError;
use otti_shared::identity::is_lowercase_hex;

use crate::auth::{Caller, Scope};
use crate::blocking::run_store_operation;
use crate::constant::{
    PROBLEM_DETAIL_CHILD_KEY_EMPTY, PROBLEM_DETAIL_CONFLICT_REPORTER_INVALID,
    PROBLEM_DETAIL_HOST_REPORTER_INVALID, PROBLEM_DETAIL_SUBJECT_REPORTER_INVALID,
    PROBLEM_TITLE_FORBIDDEN, PROBLEM_TITLE_INTERNAL, PROBLEM_TITLE_INVALID_REQUEST,
    PROBLEM_TITLE_METHOD_NOT_ALLOWED, PROBLEM_TITLE_PAYLOAD_TOO_LARGE, PROBLEM_TITLE_UNAUTHORIZED,
    PROBLEM_TITLE_UNKNOWN_INSTANCE,
};
use crate::error::ServerError;
use crate::extract::ApiJson;
use crate::state::AppState;

/// Maps an unknown conflict instance to its `409` problem error.
fn convert_to_resolve_error(error: ServerError) -> ServerError {
    match error {
        ServerError::Store(StoreError::UnknownInstance { .. }) => {
            ServerError::ConflictUnknownInstance
        }
        other => other,
    }
}

/// Records a confirmed identity link between a self-reporting subject and
/// a host-side child.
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
    caller.require_scope(&Scope::Admin)?;
    let valid_subject_reporter =
        is_lowercase_hex(&request.subject_reporter.0, NODE_IDENTITY_HEX_LENGTH);
    if !valid_subject_reporter {
        return Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_SUBJECT_REPORTER_INVALID,
        ));
    }
    let valid_host_reporter = is_lowercase_hex(&request.host_reporter.0, NODE_IDENTITY_HEX_LENGTH);
    if !valid_host_reporter {
        return Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_HOST_REPORTER_INVALID,
        ));
    }
    if request.child_key.is_empty() {
        return Err(ServerError::InvalidRequest(PROBLEM_DETAIL_CHILD_KEY_EMPTY));
    }
    let IdentityLinkRequest {
        subject_reporter,
        host_reporter,
        child_key,
    } = request;
    let now = state.get_now();
    run_store_operation(state.store.clone(), move |store| {
        store.link(&subject_reporter, &host_reporter, &child_key, now)
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes the identity decision of the self-reporting subject with reporter
/// `subject_reporter`.
// `utoipa::path` needs a literal path; tests/openapi_read.rs checks the
// document contains `constant::IDENTITY_LINK_DELETE_PATH`.
#[utoipa::path(
    delete,
    path = "/v1/identity-links/{subject_reporter}",
    params(("subject_reporter" = String, Path, description = "Reporter of the self-reporting subject")),
    responses(
        (status = 204, description = "Identity link removed"),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn delete_identity_link(
    State(state): State<AppState>,
    caller: Caller,
    Path(subject_reporter): Path<String>,
) -> Result<StatusCode, ServerError> {
    caller.require_scope(&Scope::Admin)?;
    if !is_lowercase_hex(&subject_reporter, NODE_IDENTITY_HEX_LENGTH) {
        return Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_SUBJECT_REPORTER_INVALID,
        ));
    }
    let subject_reporter = ReporterId(subject_reporter);
    run_store_operation(state.store.clone(), move |store| {
        store.unlink(&subject_reporter)
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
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
    caller.require_scope(&Scope::Admin)?;
    let valid_reporter = is_lowercase_hex(&request.reporter.0, NODE_IDENTITY_HEX_LENGTH);
    if !valid_reporter {
        return Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_CONFLICT_REPORTER_INVALID,
        ));
    }
    let ConflictResolveRequest {
        reporter,
        instance_id,
    } = request;
    run_store_operation(state.store.clone(), move |store| {
        store.resolve_conflict(&reporter, instance_id)
    })
    .await
    .map_err(convert_to_resolve_error)?;
    Ok(StatusCode::NO_CONTENT)
}

//! Report ingestion, heartbeat and leaving endpoints.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use otti_api::constant::PROBLEM_CONTENT_TYPE;
use otti_api::{Heartbeat, HeartbeatReply, Leaving, Problem, Report};

use crate::auth::Caller;
use crate::constant::{
    PROBLEM_TITLE_FORBIDDEN, PROBLEM_TITLE_INTERNAL, PROBLEM_TITLE_INVALID_REQUEST,
    PROBLEM_TITLE_METHOD_NOT_ALLOWED, PROBLEM_TITLE_PAYLOAD_TOO_LARGE, PROBLEM_TITLE_UNAUTHORIZED,
};
use crate::error::ServerError;
use crate::extract::ApiJson;
use crate::state::AppState;

/// Stores a full snapshot for the reporter bound to the token.
// The `utoipa::path` macro needs a literal path; tests/openapi_reports.rs
// checks the document contains `constant::REPORTS_PATH`.
#[utoipa::path(
    post,
    path = "/v1/reports",
    request_body = Report,
    responses(
        (status = 204, description = "Report stored"),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn put_report(
    State(_state): State<AppState>,
    _caller: Caller,
    ApiJson(_report): ApiJson<Report>,
) -> Result<StatusCode, ServerError> {
    todo!()
}

/// Renews the reporter's lease and answers whether a full snapshot is needed.
// The `utoipa::path` macro needs a literal path; tests/openapi_reports.rs
// checks the document contains `constant::HEARTBEAT_PATH`.
#[utoipa::path(
    post,
    path = "/v1/heartbeat",
    request_body = Heartbeat,
    responses(
        (status = 200, description = "Whether the agent must send a full snapshot", body = HeartbeatReply),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn record_heartbeat(
    State(_state): State<AppState>,
    _caller: Caller,
    ApiJson(_heartbeat): ApiJson<Heartbeat>,
) -> Result<Json<HeartbeatReply>, ServerError> {
    todo!()
}

/// Records the reporter's planned shutdown as a leaving lease.
// The `utoipa::path` macro needs a literal path; tests/openapi_reports.rs
// checks the document contains `constant::LEAVING_PATH`.
#[utoipa::path(
    post,
    path = "/v1/leaving",
    request_body = Leaving,
    responses(
        (status = 204, description = "Leaving recorded"),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn record_leaving(
    State(_state): State<AppState>,
    _caller: Caller,
    ApiJson(_leaving): ApiJson<Leaving>,
) -> Result<StatusCode, ServerError> {
    todo!()
}

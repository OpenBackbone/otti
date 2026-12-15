//! Handlers of the `/v1` API.

use axum::Json;
use otti_api::constant::{API_VERSION, PROBLEM_CONTENT_TYPE};
use otti_api::{Meta, Problem};

use crate::constant::{
    PROBLEM_TITLE_INTERNAL, PROBLEM_TITLE_METHOD_NOT_ALLOWED, PROBLEM_TITLE_NOT_FOUND,
    PROBLEM_TITLE_PAYLOAD_TOO_LARGE, SERVER_VERSION,
};
use crate::error::ServerError;

/// Returns the API version and the server version.
// `utoipa::path` needs a literal path; tests/openapi.rs checks the document
// contains `constant::META_PATH` so the literal cannot drift from the constant.
#[utoipa::path(
    get,
    path = "/v1/meta",
    responses(
        (status = 200, description = "API and server versions", body = Meta),
        (status = 404, description = PROBLEM_TITLE_NOT_FOUND, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn get_meta() -> Json<Meta> {
    Json(Meta {
        api_version: API_VERSION.to_owned(),
        server_version: SERVER_VERSION.to_owned(),
    })
}

/// Answers every unmatched route with the `404 not_found` problem.
pub async fn handle_not_found() -> ServerError {
    ServerError::RouteNotFound
}

/// Answers a known route called with an unsupported method with the `405`
/// problem.
pub async fn handle_method_not_allowed() -> ServerError {
    ServerError::MethodNotAllowed
}

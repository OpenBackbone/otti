//! Handlers of the `/v1` API.

use axum::Json;
use otti_api::Meta;

use crate::error::ServerError;

/// Returns the API version and the server version.
// `utoipa::path` needs a literal path; tests/openapi.rs checks the document
// contains `constant::META_PATH` so the literal cannot drift from the constant.
#[utoipa::path(
    get,
    path = "/v1/meta",
    responses(
        (status = 200, description = "API and server versions", body = Meta)
    )
)]
pub async fn get_meta() -> Json<Meta> {
    todo!()
}

/// Answers every unmatched route with the `404 not_found` problem.
pub async fn handle_not_found() -> ServerError {
    todo!()
}

//! Building the API router and its OpenAPI document.

use axum::Router;
use utoipa::openapi::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::state::AppState;

/// Registers every `/v1` handler on an OpenAPI router with the shared state
/// type.
pub fn build_openapi_router() -> OpenApiRouter<AppState> {
    todo!()
}

/// Builds the HTTP router with the problem fallback applied to unmatched
/// routes.
pub fn build_router(state: AppState) -> Router {
    let _ = state;
    todo!()
}

/// Builds the OpenAPI document for every route in [`build_openapi_router`].
pub fn build_openapi() -> OpenApi {
    todo!()
}

//! Building the API router and its OpenAPI document.

use axum::Router;
use otti_api::constant::API_VERSION;
use otti_api::{Meta, Problem};
use utoipa::openapi::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::constant::OPENAPI_TITLE;
use crate::state::AppState;

/// OpenAPI metadata and reusable schemas merged with the router's paths.
#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = OPENAPI_TITLE, version = API_VERSION),
    components(schemas(Meta, Problem))
)]
struct ApiDocument;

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

/// Builds the OpenAPI document for every route in [`build_openapi_router`],
/// merged with the document derived by `ApiDocument`.
pub fn build_openapi() -> OpenApi {
    let _ = <ApiDocument as utoipa::OpenApi>::openapi;
    todo!()
}

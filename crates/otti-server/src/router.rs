//! Building the API router and its OpenAPI document.

use axum::Router;
use otti_api::constant::API_VERSION;
use otti_api::{Meta, Problem};
use utoipa::OpenApi as _;
use utoipa::openapi::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::constant::OPENAPI_TITLE;
use crate::routes::{__path_get_meta, get_meta, handle_method_not_allowed, handle_not_found};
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
    OpenApiRouter::new().routes(routes!(get_meta))
}

/// Builds the HTTP router with the problem fallback applied to unmatched
/// routes.
pub fn build_router(state: AppState) -> Router {
    let router: Router = build_openapi_router().with_state(state).into();
    router
        .fallback(handle_not_found)
        .method_not_allowed_fallback(handle_method_not_allowed)
}

/// Builds the OpenAPI document for every route in [`build_openapi_router`],
/// merged with the document derived by `ApiDocument`.
pub fn build_openapi() -> OpenApi {
    let (_, mut openapi) = build_openapi_router().split_for_parts();
    let api_document = ApiDocument::openapi();
    openapi.info = api_document.info.clone();
    openapi.merge(api_document);
    openapi
}

//! Building the API router and its OpenAPI document.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use otti_api::constant::API_VERSION;
use otti_api::{
    BlastRadiusSource, Change, ChangeOpenRequest, ChangeOpenResponse, ChangeRenewRequest,
    ChangeState, ChangeTouch, ConflictResolveRequest, Edge, EdgeKind, Graph, Heartbeat,
    HeartbeatReply, IdentityKey, IdentityLinkRequest, Impact, ImpactEntry, JoinRequest,
    JoinResponse, JoinTokenCreateRequest, LabelCheckRequest, LabelCheckResponse, Leaving, Liveness,
    Meta, Node, NodeLookup, NodeState, PathStep, Problem, Report, ReportedNode, Severity,
    TokenCreateRequest, TokenCreateResponse, TokenScope, TokenSummary, Violation,
};
use utoipa::OpenApi as _;
use utoipa::openapi::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::change_routes::{
    __path_abandon_change, __path_close_change, __path_get_change, __path_list_changes,
    __path_open_change, __path_renew_change, abandon_change, close_change, get_change,
    list_changes, open_change, renew_change,
};
use crate::constant::{OPENAPI_DESCRIPTION, OPENAPI_TITLE};
use crate::error::ServerError;
use crate::identity_routes::{
    __path_create_identity_link, __path_delete_identity_link, __path_resolve_conflict,
    create_identity_link, delete_identity_link, resolve_conflict,
};
use crate::read_routes::{
    __path_check_labels, __path_get_graph, __path_get_impact, __path_lookup_nodes, check_labels,
    get_graph, get_impact, lookup_nodes,
};
use crate::report_routes::{
    __path_put_report, __path_record_heartbeat, __path_record_leaving, put_report,
    record_heartbeat, record_leaving,
};
use crate::routes::{__path_get_meta, get_meta, handle_method_not_allowed, handle_not_found};
use crate::state::AppState;
use crate::token_routes::{
    __path_create_join_token, __path_create_token, __path_join, __path_list_tokens,
    __path_revoke_token, create_join_token, create_token, join, list_tokens, revoke_token,
};

/// OpenAPI metadata and reusable schemas merged with the router's paths.
#[derive(utoipa::OpenApi)]
#[openapi(
    info(
        title = OPENAPI_TITLE,
        description = OPENAPI_DESCRIPTION,
        version = API_VERSION
    ),
    components(schemas(
        Meta,
        Problem,
        Graph,
        Node,
        Edge,
        EdgeKind,
        NodeState,
        Severity,
        Violation,
        Impact,
        ImpactEntry,
        PathStep,
        NodeLookup,
        LabelCheckRequest,
        LabelCheckResponse,
        IdentityLinkRequest,
        ConflictResolveRequest,
        Change,
        ChangeState,
        ChangeTouch,
        ChangeOpenRequest,
        ChangeOpenResponse,
        BlastRadiusSource,
        ChangeRenewRequest,
        TokenScope,
        TokenSummary,
        TokenCreateRequest,
        TokenCreateResponse,
        JoinTokenCreateRequest,
        JoinRequest,
        JoinResponse,
        Report,
        ReportedNode,
        Liveness,
        IdentityKey,
        Heartbeat,
        HeartbeatReply,
        Leaving
    ))
)]
struct ApiDocument;

/// Registers every `/v1` handler on an OpenAPI router with the shared state
/// type.
pub fn build_openapi_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_meta))
        .routes(routes!(get_graph))
        .routes(routes!(lookup_nodes))
        .routes(routes!(get_impact))
        .routes(routes!(check_labels))
        .routes(routes!(create_identity_link))
        .routes(routes!(delete_identity_link))
        .routes(routes!(resolve_conflict))
        .routes(routes!(list_changes, open_change))
        .routes(routes!(get_change))
        .routes(routes!(renew_change))
        .routes(routes!(close_change))
        .routes(routes!(abandon_change))
        .routes(routes!(join))
        .routes(routes!(create_join_token))
        .routes(routes!(list_tokens))
        .routes(routes!(create_token))
        .routes(routes!(revoke_token))
        .routes(routes!(put_report))
        .routes(routes!(record_heartbeat))
        .routes(routes!(record_leaving))
}

/// Builds the HTTP router with the problem fallback applied to unmatched
/// routes.
pub fn build_router(state: AppState) -> Router {
    let max_request_body_bytes = state.config.max_request_body_bytes;
    let router: Router = build_openapi_router().with_state(state).into();
    router
        .fallback(handle_not_found)
        .method_not_allowed_fallback(handle_method_not_allowed)
        .layer(DefaultBodyLimit::max(max_request_body_bytes))
        .layer(from_fn_with_state(
            max_request_body_bytes,
            handle_request_body_limit,
        ))
}

/// Rejects request bodies larger than the configured limit with a `413`
/// problem before a handler sees them.
async fn handle_request_body_limit(
    State(max_request_body_bytes): State<usize>,
    request: Request,
    next: Next,
) -> Response {
    let (parts, body) = request.into_parts();
    let bytes = match to_bytes(body, max_request_body_bytes).await {
        Ok(bytes) => bytes,
        Err(_) => return ServerError::PayloadTooLarge.into_response(),
    };
    next.run(Request::from_parts(parts, Body::from(bytes)))
        .await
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

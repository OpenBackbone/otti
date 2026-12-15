//! Read query endpoints: graph, node lookup, impact and label checks.

use axum::Json;
use axum::extract::{RawQuery, State};
use axum::http::HeaderMap;
use axum::response::Response;
use otti_api::constant::PROBLEM_CONTENT_TYPE;
use otti_api::{Graph, Impact, LabelCheckRequest, LabelCheckResponse, NodeLookup, Problem};

use crate::auth::Caller;
use crate::constant::{
    PROBLEM_TITLE_FORBIDDEN, PROBLEM_TITLE_IMPACT_ROOT_AMBIGUOUS,
    PROBLEM_TITLE_IMPACT_ROOT_NOT_FOUND, PROBLEM_TITLE_INTERNAL, PROBLEM_TITLE_INVALID_REQUEST,
    PROBLEM_TITLE_METHOD_NOT_ALLOWED, PROBLEM_TITLE_PAYLOAD_TOO_LARGE, PROBLEM_TITLE_UNAUTHORIZED,
};
use crate::error::ServerError;
use crate::extract::ApiJson;
use crate::state::AppState;

/// Returns the current graph as JSON with its revision as a strong `ETag`,
/// or `304` when `If-None-Match` matches.
// `utoipa::path` needs a literal path; tests/openapi_read.rs checks the
// document contains `constant::GRAPH_PATH`.
#[utoipa::path(
    get,
    path = "/v1/graph",
    responses(
        (status = 200, description = "Current graph", body = Graph,
            headers(("ETag" = String, description = "Strong entity tag of the graph revision"))),
        (status = 304, description = "Graph unchanged for the request's If-None-Match",
            headers(("ETag" = String, description = "Strong entity tag of the graph revision"))),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn get_graph(
    State(state): State<AppState>,
    caller: Caller,
    headers: HeaderMap,
) -> Result<Response, ServerError> {
    let _ = (state, caller, headers);
    todo!()
}

/// Returns the nodes whose public ID or alias matches the `query` parameter
/// with the graph's strong `ETag`, or `304` when `If-None-Match` matches.
// `utoipa::path` needs a literal path; tests/openapi_read.rs checks the
// document contains `constant::NODES_PATH`.
#[utoipa::path(
    get,
    path = "/v1/nodes",
    params(("query" = String, Query, description = "Public ID or alias to look up")),
    responses(
        (status = 200, description = "Nodes matching the query", body = NodeLookup,
            headers(("ETag" = String, description = "Strong entity tag of the graph revision"))),
        (status = 304, description = "Graph unchanged for the request's If-None-Match",
            headers(("ETag" = String, description = "Strong entity tag of the graph revision"))),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn lookup_nodes(
    State(state): State<AppState>,
    caller: Caller,
    RawQuery(raw_query): RawQuery,
) -> Result<Response, ServerError> {
    let _ = (state, caller, raw_query);
    todo!()
}

/// Returns the impact of a failure of the node matched by the `root` query
/// with the graph's strong `ETag`, or `304` when `If-None-Match` matches.
// `utoipa::path` needs a literal path; tests/openapi_read.rs checks the
// document contains `constant::IMPACT_PATH`.
#[utoipa::path(
    get,
    path = "/v1/impact",
    params(("root" = String, Query, description = "Public ID or alias of the root node")),
    responses(
        (status = 200, description = "Nodes affected when the root fails", body = Impact,
            headers(("ETag" = String, description = "Strong entity tag of the graph revision"))),
        (status = 304, description = "Graph unchanged for the request's If-None-Match",
            headers(("ETag" = String, description = "Strong entity tag of the graph revision"))),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 404, description = PROBLEM_TITLE_IMPACT_ROOT_NOT_FOUND, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 409, description = PROBLEM_TITLE_IMPACT_ROOT_AMBIGUOUS, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn get_impact(
    State(state): State<AppState>,
    caller: Caller,
    RawQuery(raw_query): RawQuery,
) -> Result<Response, ServerError> {
    let _ = (state, caller, raw_query);
    todo!()
}

/// Checks candidate labels against the stored graph without storing
/// anything and returns the violations.
// `utoipa::path` needs a literal path; tests/openapi_read.rs checks the
// document contains `constant::CHECK_PATH`.
#[utoipa::path(
    post,
    path = "/v1/check",
    request_body = LabelCheckRequest,
    responses(
        (status = 200, description = "Violations the candidate labels would raise", body = LabelCheckResponse),
        (status = 400, description = PROBLEM_TITLE_INVALID_REQUEST, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 401, description = PROBLEM_TITLE_UNAUTHORIZED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 403, description = PROBLEM_TITLE_FORBIDDEN, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 405, description = PROBLEM_TITLE_METHOD_NOT_ALLOWED, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 413, description = PROBLEM_TITLE_PAYLOAD_TOO_LARGE, body = Problem, content_type = PROBLEM_CONTENT_TYPE),
        (status = 500, description = PROBLEM_TITLE_INTERNAL, body = Problem, content_type = PROBLEM_CONTENT_TYPE)
    )
)]
pub async fn check_labels(
    State(state): State<AppState>,
    caller: Caller,
    ApiJson(request): ApiJson<LabelCheckRequest>,
) -> Result<Json<LabelCheckResponse>, ServerError> {
    let _ = (state, caller, request);
    todo!()
}

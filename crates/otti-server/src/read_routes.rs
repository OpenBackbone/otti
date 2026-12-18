//! Read query endpoints: graph, node lookup, impact and label checks.

use axum::Json;
use axum::extract::{RawQuery, State};
use axum::http::HeaderMap;
use axum::response::Response;
use otti_api::constant::{METADATA_FILTER_PARAMETER_PREFIX, PROBLEM_CONTENT_TYPE};
use otti_api::{
    Graph, Impact, ImpactError, LabelCheckRequest, LabelCheckResponse, NodeId, NodeLookup, Problem,
};
use otti_core::graph;
use otti_core::labels;
use otti_core::model::Model;
use otti_core::query;
use otti_core::references::HostContext;

use crate::auth::{Caller, Scope};
use crate::blocking::run_store_operation;
use crate::constant::{
    IMPACT_ROOT_PARAMETER, NODES_QUERY_PARAMETER, OPENAPI_METADATA_FILTER_DESCRIPTION,
    PROBLEM_DETAIL_HOST_EMPTY, PROBLEM_DETAIL_QUERY_VALUE_EMPTY, PROBLEM_TITLE_FORBIDDEN,
    PROBLEM_TITLE_IMPACT_ROOT_AMBIGUOUS, PROBLEM_TITLE_IMPACT_ROOT_NOT_FOUND,
    PROBLEM_TITLE_INTERNAL, PROBLEM_TITLE_INVALID_REQUEST, PROBLEM_TITLE_METHOD_NOT_ALLOWED,
    PROBLEM_TITLE_PAYLOAD_TOO_LARGE, PROBLEM_TITLE_UNAUTHORIZED,
};
use crate::error::ServerError;
use crate::etag::{build_entity_tag, build_json_response_with_etag};
use crate::extract::ApiJson;
use crate::metadata_filter::{
    MetadataFilter, filter_graph, filter_node_lookup, parse_metadata_filters,
};
use crate::query::get_required_query_parameter;
use crate::state::AppState;

/// Parses metadata filters only when the raw query carries a metadata
/// parameter, preserving unfiltered read requests until filtering is
/// implemented.
fn parse_metadata_filters_if_requested(
    raw_query: Option<&str>,
) -> Result<Vec<MetadataFilter>, ServerError> {
    if raw_query.is_some_and(|query| query.contains(METADATA_FILTER_PARAMETER_PREFIX)) {
        return parse_metadata_filters(raw_query);
    }
    Ok(Vec::new())
}

/// Loads the graph model from the store on a blocking task.
async fn load_model(state: &AppState) -> Result<Model, ServerError> {
    let now = state.get_now();
    let server_boot = state.server_boot;
    let config = state.config.core.clone();
    run_store_operation(state.store.clone(), move |store| {
        let inputs = store.load()?;
        Ok(graph::build_model(&inputs, now, server_boot, &config))
    })
    .await
}

/// Builds the ambiguous impact error with sorted candidate IDs.
fn build_impact_ambiguous_error(candidates: Vec<NodeId>) -> ServerError {
    let mut candidate_ids: Vec<String> = candidates.into_iter().map(|node_id| node_id.0).collect();
    candidate_ids.sort();
    ServerError::ImpactRootAmbiguous {
        candidates: candidate_ids,
    }
}

/// Returns the current graph as JSON with its revision as a strong `ETag`,
/// or `304` when `If-None-Match` matches.
// `utoipa::path` needs a literal path; tests/openapi_read.rs checks the
// document contains `constant::GRAPH_PATH`.
#[utoipa::path(
    get,
    path = "/v1/graph",
    params(("metadata.<key>" = Option<String>, Query, description = OPENAPI_METADATA_FILTER_DESCRIPTION)),
    responses(
        (status = 200, description = "Current graph", body = Graph,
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
pub async fn get_graph(
    State(state): State<AppState>,
    caller: Caller,
    headers: HeaderMap,
    RawQuery(raw_query): RawQuery,
) -> Result<Response, ServerError> {
    caller.require_scope(&Scope::Read)?;
    let metadata_filters = parse_metadata_filters_if_requested(raw_query.as_deref())?;
    let now = state.get_now();
    let server_boot = state.server_boot;
    let config = state.config.core.clone();
    let graph = run_store_operation(state.store.clone(), move |store| {
        let inputs = store.load()?;
        Ok(graph::build_graph(&inputs, now, server_boot, &config))
    })
    .await?;
    let graph = match metadata_filters.is_empty() {
        true => graph,
        false => filter_graph(graph, &metadata_filters),
    };
    let entity_tag = build_entity_tag(&graph.revision);
    Ok(build_json_response_with_etag(&headers, &entity_tag, graph))
}

/// Returns the nodes whose public ID or alias matches the `query` parameter
/// with the graph's strong `ETag`, or `304` when `If-None-Match` matches.
// `utoipa::path` needs a literal path; tests/openapi_read.rs checks the
// document contains `constant::NODES_PATH`.
#[utoipa::path(
    get,
    path = "/v1/nodes",
    params(
        ("query" = Option<String>, Query, description = "Public ID or alias to look up; optional with a metadata filter"),
        ("metadata.<key>" = Option<String>, Query, description = OPENAPI_METADATA_FILTER_DESCRIPTION)
    ),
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
    headers: HeaderMap,
    RawQuery(raw_query): RawQuery,
) -> Result<Response, ServerError> {
    caller.require_scope(&Scope::Read)?;
    let metadata_filters = parse_metadata_filters_if_requested(raw_query.as_deref())?;
    let query_value = get_required_query_parameter(raw_query.as_deref(), NODES_QUERY_PARAMETER)?;
    if query_value.is_empty() {
        return Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_QUERY_VALUE_EMPTY,
        ));
    }
    let model = load_model(&state).await?;
    let matched = query::lookup_nodes(&model, &query_value);
    let nodes = matched
        .iter()
        .filter_map(|node_id| model.get_node(node_id).cloned())
        .collect();
    let mut lookup = NodeLookup { nodes };
    if !metadata_filters.is_empty() {
        filter_node_lookup(&mut lookup, &metadata_filters);
    }
    let entity_tag = build_entity_tag(model.get_revision());
    Ok(build_json_response_with_etag(&headers, &entity_tag, lookup))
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
    headers: HeaderMap,
    RawQuery(raw_query): RawQuery,
) -> Result<Response, ServerError> {
    caller.require_scope(&Scope::Read)?;
    let root = get_required_query_parameter(raw_query.as_deref(), IMPACT_ROOT_PARAMETER)?;
    if root.is_empty() {
        return Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_QUERY_VALUE_EMPTY,
        ));
    }
    let model = load_model(&state).await?;
    let impact = match query::compute_impact(&model, &root) {
        Ok(impact) => impact,
        Err(ImpactError::NotFound { .. }) => return Err(ServerError::ImpactRootNotFound),
        Err(ImpactError::Ambiguous { candidates }) => {
            return Err(build_impact_ambiguous_error(candidates));
        }
    };
    let entity_tag = build_entity_tag(model.get_revision());
    Ok(build_json_response_with_etag(&headers, &entity_tag, impact))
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
    caller.require_scope(&Scope::Read)?;
    let LabelCheckRequest {
        labels: candidate_labels,
        host,
        group,
    } = request;
    if host.is_empty() {
        return Err(ServerError::InvalidRequest(PROBLEM_DETAIL_HOST_EMPTY));
    }
    let context = HostContext {
        node: None,
        host,
        group,
    };
    let model = load_model(&state).await?;
    let violations = labels::check_labels(&candidate_labels, &context, &model, &state.config.core);
    Ok(Json(LabelCheckResponse { violations }))
}

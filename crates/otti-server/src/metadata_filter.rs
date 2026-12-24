//! Parsing and application of `metadata.<key>=<value>` read query filters.

use std::collections::BTreeSet;

use otti_api::{Graph, Node, NodeLookup};
use otti_shared::constant::EMPTY_QUERY_COMPONENT;
use otti_shared::metadata::{MetadataError, parse_metadata_query_filters};

use crate::constant::{
    NODES_QUERY_PARAMETER, PROBLEM_DETAIL_DUPLICATE_METADATA_FILTER,
    PROBLEM_DETAIL_INVALID_METADATA_FILTER, PROBLEM_DETAIL_METADATA_FILTER_EMPTY,
    PROBLEM_DETAIL_NODES_FILTER_REQUIRED, PROBLEM_DETAIL_QUERY_VALUE_EMPTY,
};
use crate::error::ServerError;
use crate::query::{build_invalid_query_error, get_optional_query_parameter};

pub use otti_api::MetadataFilter;

fn build_invalid_metadata_filter_error() -> ServerError {
    ServerError::InvalidRequest(PROBLEM_DETAIL_INVALID_METADATA_FILTER)
}

fn build_empty_metadata_filter_error() -> ServerError {
    ServerError::InvalidRequest(PROBLEM_DETAIL_METADATA_FILTER_EMPTY)
}

fn build_duplicate_metadata_filter_error() -> ServerError {
    ServerError::InvalidRequest(PROBLEM_DETAIL_DUPLICATE_METADATA_FILTER)
}

fn convert_to_server_error(error: MetadataError) -> ServerError {
    match error {
        MetadataError::InvalidQueryEncoding => build_invalid_query_error(),
        MetadataError::InvalidFilterEncoding => build_invalid_metadata_filter_error(),
        MetadataError::EmptyFilterKey | MetadataError::EmptyFilterValue => {
            build_empty_metadata_filter_error()
        }
        MetadataError::DuplicateFilterKey { .. } => build_duplicate_metadata_filter_error(),
        MetadataError::InvalidLabelKey { .. }
        | MetadataError::InvalidMetadataKey { .. }
        | MetadataError::InvalidFilterArgument { .. } => build_invalid_metadata_filter_error(),
    }
}

/// Parses repeatable percent-decoded `metadata.<key>=<value>` query
/// parameters, rejecting malformed percent-encoding in any query key or
/// metadata filter value, empty keys or values and duplicate keys with `400
/// invalid_request`.
pub fn parse_metadata_filters(raw_query: Option<&str>) -> Result<Vec<MetadataFilter>, ServerError> {
    parse_metadata_query_filters(raw_query).map_err(convert_to_server_error)
}

/// Parses the `/v1/nodes` query and metadata filters, requiring `query` or at
/// least one metadata filter.
pub(crate) fn parse_nodes_request_parameters(
    raw_query: Option<&str>,
) -> Result<(Option<String>, Vec<MetadataFilter>), ServerError> {
    let metadata_filters = parse_metadata_filters(raw_query)?;
    let query = get_optional_query_parameter(raw_query, NODES_QUERY_PARAMETER)?;
    if query.as_deref() == Some(EMPTY_QUERY_COMPONENT) {
        return Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_QUERY_VALUE_EMPTY,
        ));
    }
    if query.is_none() && metadata_filters.is_empty() {
        return Err(ServerError::InvalidRequest(
            PROBLEM_DETAIL_NODES_FILTER_REQUIRED,
        ));
    }
    Ok((query, metadata_filters))
}

/// Returns whether `node` matches every metadata filter by exact string
/// equality.
fn matches_metadata_filters(node: &Node, filters: &[MetadataFilter]) -> bool {
    filters.iter().all(|filter| {
        node.metadata
            .get(&filter.key)
            .is_some_and(|value| value.as_str() == Some(filter.value.as_str()))
    })
}

/// Retains nodes matching every filter, edges with both endpoints retained,
/// and violations about retained nodes or no node; keeps the base revision.
pub fn filter_graph(mut graph: Graph, filters: &[MetadataFilter]) -> Graph {
    let mut retained_ids = BTreeSet::new();
    graph.nodes.retain(|node| {
        let matches = matches_metadata_filters(node, filters);
        if matches {
            retained_ids.insert(node.id.clone());
        }
        matches
    });
    graph
        .edges
        .retain(|edge| retained_ids.contains(&edge.from) && retained_ids.contains(&edge.to));
    graph.violations.retain(|violation| {
        violation
            .node
            .as_ref()
            .is_none_or(|node_id| retained_ids.contains(node_id))
    });
    graph
}

/// Retains the nodes of `lookup` that match every metadata filter.
pub(crate) fn filter_node_lookup(lookup: &mut NodeLookup, filters: &[MetadataFilter]) {
    lookup
        .nodes
        .retain(|node| matches_metadata_filters(node, filters));
}

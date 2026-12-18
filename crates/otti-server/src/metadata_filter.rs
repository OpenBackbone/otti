//! Parsing and application of `metadata.<key>=<value>` read query filters.

use std::collections::BTreeSet;

use crate::constant::{
    EMPTY_QUERY_COMPONENT, NODES_QUERY_PARAMETER, PROBLEM_DETAIL_DUPLICATE_METADATA_FILTER,
    PROBLEM_DETAIL_INVALID_METADATA_FILTER, PROBLEM_DETAIL_INVALID_QUERY,
    PROBLEM_DETAIL_METADATA_FILTER_EMPTY, PROBLEM_DETAIL_NODES_FILTER_REQUIRED,
    PROBLEM_DETAIL_QUERY_VALUE_EMPTY, QUERY_KEY_VALUE_SEPARATOR, QUERY_PARAMETER_SEPARATOR,
};
use crate::error::ServerError;
use crate::query::{decode_query_component, get_optional_query_parameter};
use otti_api::constant::METADATA_FILTER_PARAMETER_PREFIX;
use otti_api::{Graph, Node, NodeLookup};

/// One exact metadata equality filter from a read endpoint query parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataFilter {
    /// Node metadata key to match.
    pub key: String,
    /// Exact metadata string value to match.
    pub value: String,
}

fn build_invalid_metadata_filter_error() -> ServerError {
    ServerError::InvalidRequest(PROBLEM_DETAIL_INVALID_METADATA_FILTER)
}

fn build_empty_metadata_filter_error() -> ServerError {
    ServerError::InvalidRequest(PROBLEM_DETAIL_METADATA_FILTER_EMPTY)
}

fn build_duplicate_metadata_filter_error() -> ServerError {
    ServerError::InvalidRequest(PROBLEM_DETAIL_DUPLICATE_METADATA_FILTER)
}

fn build_invalid_query_error() -> ServerError {
    ServerError::InvalidRequest(PROBLEM_DETAIL_INVALID_QUERY)
}

/// Builds one filter from a decoded metadata key and raw query value.
fn build_metadata_filter(key: &str, raw_value: &str) -> Result<MetadataFilter, ServerError> {
    if !otti_api::is_valid_metadata_key(key) {
        return Err(build_empty_metadata_filter_error());
    }
    let value =
        decode_query_component(raw_value).ok_or_else(build_invalid_metadata_filter_error)?;
    if value.is_empty() {
        return Err(build_empty_metadata_filter_error());
    }
    Ok(MetadataFilter {
        key: key.to_owned(),
        value,
    })
}

/// Parses repeatable percent-decoded `metadata.<key>=<value>` query
/// parameters, rejecting malformed percent-encoding in any query key or
/// metadata filter value, empty keys or values and duplicate keys with `400
/// invalid_request`.
pub fn parse_metadata_filters(raw_query: Option<&str>) -> Result<Vec<MetadataFilter>, ServerError> {
    let Some(raw_query) = raw_query else {
        return Ok(Vec::new());
    };
    let mut filters = Vec::new();
    let mut keys = BTreeSet::new();
    for pair in raw_query.split(QUERY_PARAMETER_SEPARATOR) {
        let (raw_key, raw_value) = pair
            .split_once(QUERY_KEY_VALUE_SEPARATOR)
            .unwrap_or((pair, EMPTY_QUERY_COMPONENT));
        let key = match decode_query_component(raw_key) {
            Some(key) => key,
            None if raw_key.starts_with(METADATA_FILTER_PARAMETER_PREFIX) => {
                return Err(build_invalid_metadata_filter_error());
            }
            None => return Err(build_invalid_query_error()),
        };
        let Some(metadata_key) = key.strip_prefix(METADATA_FILTER_PARAMETER_PREFIX) else {
            continue;
        };
        let filter = build_metadata_filter(metadata_key, raw_value)?;
        if !keys.insert(filter.key.clone()) {
            return Err(build_duplicate_metadata_filter_error());
        }
        filters.push(filter);
    }
    Ok(filters)
}

/// Parses the `/v1/nodes` query and metadata filters, requiring `query` or at
/// least one metadata filter.
pub fn parse_nodes_request_parameters(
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
pub fn matches_metadata_filters(node: &Node, filters: &[MetadataFilter]) -> bool {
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
pub fn filter_node_lookup(lookup: &mut NodeLookup, filters: &[MetadataFilter]) {
    lookup
        .nodes
        .retain(|node| matches_metadata_filters(node, filters));
}

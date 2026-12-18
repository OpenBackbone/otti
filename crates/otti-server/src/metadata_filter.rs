//! Parsing and application of `metadata.<key>=<value>` read query filters.

use otti_api::{Graph, Node, NodeLookup};

use crate::error::ServerError;

/// One exact metadata equality filter from a read endpoint query parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataFilter {
    /// Node metadata key to match.
    pub key: String,
    /// Exact metadata string value to match.
    pub value: String,
}

/// Parses repeatable percent-decoded `metadata.<key>=<value>` query
/// parameters, rejecting malformed encoding, empty keys or values and
/// duplicate keys with `400 invalid_request`.
pub fn parse_metadata_filters(raw_query: Option<&str>) -> Result<Vec<MetadataFilter>, ServerError> {
    let _ = raw_query;
    todo!()
}

/// Parses the `/v1/nodes` query and metadata filters, requiring `query` or at
/// least one metadata filter.
pub fn parse_nodes_request_parameters(
    raw_query: Option<&str>,
) -> Result<(Option<String>, Vec<MetadataFilter>), ServerError> {
    let _ = raw_query;
    todo!()
}

/// Returns whether `node` matches every metadata filter by exact string
/// equality.
pub fn matches_metadata_filters(node: &Node, filters: &[MetadataFilter]) -> bool {
    let _ = (node, filters);
    todo!()
}

/// Retains nodes matching every filter, edges with both endpoints retained,
/// and violations about retained nodes or no node; keeps the base revision.
pub fn filter_graph(graph: Graph, filters: &[MetadataFilter]) -> Graph {
    let _ = (graph, filters);
    todo!()
}

/// Retains the nodes of `lookup` that match every metadata filter.
pub fn filter_node_lookup(lookup: &mut NodeLookup, filters: &[MetadataFilter]) {
    let _ = (lookup, filters);
    todo!()
}

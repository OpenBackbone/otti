//! Shared declared and producer node metadata rules.
//!
//! Label declarations use `io.otti.metadata.<key>` with a JSON string value.
//! Producer metadata under `agent.`, `docker.` and `proxy.` always wins over
//! declarations; other declared keys override reported metadata.

use std::collections::BTreeMap;

use serde_json::Value;

/// Returns whether `key` is a valid metadata key: non-empty and not
/// whitespace-only.
pub fn is_valid_metadata_key(key: &str) -> bool {
    let _ = key;
    todo!()
}

/// Returns whether `key` belongs to a reserved producer metadata prefix.
pub fn has_reserved_metadata_prefix(key: &str) -> bool {
    let _ = key;
    todo!()
}

/// Extracts declared metadata values from `io.otti.metadata.<key>` labels.
pub fn parse_declared_metadata(labels: &BTreeMap<String, String>) -> BTreeMap<String, Value> {
    let _ = labels;
    todo!()
}

/// Merges reported producer metadata with declared metadata, keeping reserved
/// producer keys and letting other declared keys override reported values.
pub fn merge_metadata(
    reported: &BTreeMap<String, Value>,
    declared: &BTreeMap<String, Value>,
) -> BTreeMap<String, Value> {
    let _ = (reported, declared);
    todo!()
}

/// Builds the effective metadata of one node from reported metadata and
/// declared labels, shared by size checks and graph extraction.
pub fn build_node_metadata(
    reported: &BTreeMap<String, Value>,
    labels: &BTreeMap<String, String>,
) -> BTreeMap<String, Value> {
    let _ = (reported, labels);
    todo!()
}

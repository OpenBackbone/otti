//! Shared declared and producer node metadata rules.
//!
//! Label declarations use `io.otti.metadata.<key>` with a JSON string value.
//! Producer metadata under `agent.`, `docker.` and `proxy.` always wins over
//! declarations; other declared keys override reported metadata, including
//! config and inventory metadata.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::constant::{METADATA_LABEL_PREFIX, METADATA_RESERVED_PREFIXES};

/// One exact metadata equality filter of the read endpoints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataFilter {
    /// Node metadata key to match.
    pub key: String,
    /// Exact metadata string value to match.
    pub value: String,
}

/// Returns whether `key` is a valid metadata key: non-empty and not
/// whitespace-only.
pub fn is_valid_metadata_key(key: &str) -> bool {
    !key.is_empty() && !key.trim().is_empty()
}

/// Returns the first key in `keys` that is empty or whitespace-only.
pub fn find_invalid_metadata_key<'a>(keys: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    keys.into_iter().find(|key| !is_valid_metadata_key(key))
}

/// Returns whether `key` belongs to a reserved producer metadata prefix.
pub fn has_reserved_metadata_prefix(key: &str) -> bool {
    METADATA_RESERVED_PREFIXES
        .iter()
        .any(|prefix| key.starts_with(prefix))
}

/// Extracts declared metadata values from `io.otti.metadata.<key>` labels.
fn parse_declared_metadata(labels: &BTreeMap<String, String>) -> BTreeMap<String, Value> {
    let declared = labels
        .iter()
        .filter_map(|(key, value)| {
            key.strip_prefix(METADATA_LABEL_PREFIX)
                .map(|metadata_key| (metadata_key.to_owned(), value.clone()))
        })
        .collect();
    convert_declared_metadata(&declared)
}

/// Converts declared string metadata into JSON string values, dropping invalid
/// and reserved-prefix keys.
pub fn convert_declared_metadata(declared: &BTreeMap<String, String>) -> BTreeMap<String, Value> {
    let mut converted = BTreeMap::new();
    for (key, value) in declared {
        if !is_valid_metadata_key(key) || has_reserved_metadata_prefix(key) {
            continue;
        }
        converted.insert(key.clone(), Value::String(value.clone()));
    }
    converted
}

/// Merges reported producer metadata with declared metadata, keeping reserved
/// producer keys and letting other declared keys override reported values.
pub fn merge_metadata(
    reported: &BTreeMap<String, Value>,
    declared: &BTreeMap<String, Value>,
) -> BTreeMap<String, Value> {
    let mut merged = reported.clone();
    for (key, value) in declared {
        if has_reserved_metadata_prefix(key) {
            continue;
        }
        merged.insert(key.clone(), value.clone());
    }
    merged
}

/// Builds the effective metadata of one node from reported metadata and
/// declared labels, shared by size checks and graph extraction.
pub fn build_node_metadata(
    reported: &BTreeMap<String, Value>,
    labels: &BTreeMap<String, String>,
) -> BTreeMap<String, Value> {
    let declared = parse_declared_metadata(labels);
    merge_metadata(reported, &declared)
}

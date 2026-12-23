//! Shared label and metadata key validation and metadata filter parsing.

use std::collections::BTreeMap;

use otti_api::MetadataFilter;

/// Neutral errors validating label or metadata keys and parsing filters.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MetadataError {
    /// A label key does not carry the required Otti label prefix.
    #[error("invalid label key {key:?}: must start with {prefix}")]
    InvalidLabelKey {
        /// Rejected label key.
        key: String,
        /// Required label prefix.
        prefix: &'static str,
    },
    /// A metadata key is empty or whitespace-only.
    #[error("invalid metadata key {key:?}")]
    InvalidMetadataKey {
        /// Rejected metadata key.
        key: String,
    },
    /// A `--metadata` argument is not a valid `<key>=<value>` filter.
    #[error("invalid metadata filter argument {argument:?}")]
    InvalidFilterArgument {
        /// Rejected argument.
        argument: String,
    },
    /// Two filters name the same metadata key.
    #[error("duplicate metadata filter key {key:?}")]
    DuplicateFilterKey {
        /// Repeated metadata key.
        key: String,
    },
    /// A metadata filter key is empty.
    #[error("metadata filter key is empty")]
    EmptyFilterKey,
    /// A metadata filter value is empty.
    #[error("metadata filter value is empty")]
    EmptyFilterValue,
    /// A query parameter key has invalid percent-encoding.
    #[error("invalid query encoding")]
    InvalidQueryEncoding,
    /// A metadata filter value has invalid percent-encoding.
    #[error("invalid metadata filter encoding")]
    InvalidFilterEncoding,
}

/// Validates that every label key starts with the Otti label prefix.
pub fn validate_label_keys(_labels: &BTreeMap<String, String>) -> Result<(), MetadataError> {
    todo!()
}

/// Validates that every metadata key is non-empty and not whitespace-only.
pub fn validate_metadata_keys(_metadata: &BTreeMap<String, String>) -> Result<(), MetadataError> {
    todo!()
}

/// Parses one `--metadata <key>=<value>` argument.
pub fn parse_metadata_filter_argument(_argument: &str) -> Result<MetadataFilter, MetadataError> {
    todo!()
}

/// Parses repeated `--metadata` arguments, rejecting malformed, empty or
/// duplicate-key filters.
pub fn parse_metadata_filter_arguments(
    _arguments: &[String],
) -> Result<Vec<MetadataFilter>, MetadataError> {
    todo!()
}

/// Builds the raw query parameter name/value pairs for metadata filters.
pub fn build_metadata_query_parameters(_filters: &[MetadataFilter]) -> Vec<(String, String)> {
    todo!()
}

/// Parses the `metadata.<key>=<value>` query filters of a raw query string.
pub fn parse_metadata_query_filters(
    _raw_query: Option<&str>,
) -> Result<Vec<MetadataFilter>, MetadataError> {
    todo!()
}

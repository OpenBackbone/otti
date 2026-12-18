//! Parsing and query encoding of CLI metadata filters.

use crate::constant::{
    LABEL_ARGUMENT_SEPARATOR, USAGE_DUPLICATE_METADATA_FILTER_PREFIX,
    USAGE_INVALID_METADATA_ARGUMENT_PREFIX,
};
use crate::error::CliError;

/// One `key=value` metadata filter from `--metadata`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataFilter {
    /// Metadata key to match.
    pub key: String,
    /// Exact metadata string value to match.
    pub value: String,
}

/// Parses one `--metadata <key>=<value>` argument.
pub fn parse_metadata_filter(argument: &str) -> Result<MetadataFilter, CliError> {
    let _ = (
        argument,
        LABEL_ARGUMENT_SEPARATOR,
        USAGE_INVALID_METADATA_ARGUMENT_PREFIX,
        USAGE_DUPLICATE_METADATA_FILTER_PREFIX,
    );
    todo!()
}

/// Parses repeated `--metadata` arguments, rejecting malformed, empty or
/// duplicate-key filters.
pub fn parse_metadata_filters(arguments: &[String]) -> Result<Vec<MetadataFilter>, CliError> {
    let _ = arguments;
    todo!()
}

/// Builds the URL-encoded query parameter pairs for metadata filters.
pub fn build_metadata_query_parameters(filters: &[MetadataFilter]) -> Vec<(String, String)> {
    let _ = filters;
    todo!()
}

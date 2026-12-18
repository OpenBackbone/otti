//! Parsing and query encoding of CLI metadata filters.

use std::collections::BTreeSet;

use otti_api::constant::METADATA_FILTER_PARAMETER_PREFIX;

use crate::constant::{
    LABEL_ARGUMENT_SEPARATOR, OUTPUT_FIELD_SEPARATOR, USAGE_DUPLICATE_METADATA_FILTER_PREFIX,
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

fn build_invalid_metadata_argument_error(argument: &str) -> CliError {
    CliError::Usage([USAGE_INVALID_METADATA_ARGUMENT_PREFIX, argument].concat())
}

fn build_duplicate_metadata_filter_error(key: &str) -> CliError {
    CliError::Usage([USAGE_DUPLICATE_METADATA_FILTER_PREFIX, key].concat())
}

/// Parses one `--metadata <key>=<value>` argument.
pub fn parse_metadata_filter(argument: &str) -> Result<MetadataFilter, CliError> {
    let Some((key, value)) = argument.split_once(LABEL_ARGUMENT_SEPARATOR) else {
        return Err(build_invalid_metadata_argument_error(argument));
    };
    if !otti_api::is_valid_metadata_key(key) || value.is_empty() {
        return Err(build_invalid_metadata_argument_error(argument));
    }
    Ok(MetadataFilter {
        key: key.to_owned(),
        value: value.to_owned(),
    })
}

/// Parses repeated `--metadata` arguments, rejecting malformed, empty or
/// duplicate-key filters.
pub fn parse_metadata_filters(arguments: &[String]) -> Result<Vec<MetadataFilter>, CliError> {
    let mut filters = Vec::with_capacity(arguments.len());
    let mut keys = BTreeSet::new();
    for argument in arguments {
        let filter = parse_metadata_filter(argument)?;
        if !keys.insert(filter.key.clone()) {
            return Err(build_duplicate_metadata_filter_error(&filter.key));
        }
        filters.push(filter);
    }
    Ok(filters)
}

/// Builds the URL-encoded query parameter pairs for metadata filters.
pub fn build_metadata_query_parameters(filters: &[MetadataFilter]) -> Vec<(String, String)> {
    filters
        .iter()
        .map(|filter| {
            (
                [METADATA_FILTER_PARAMETER_PREFIX, filter.key.as_str()].concat(),
                filter.value.clone(),
            )
        })
        .collect()
}

/// Formats metadata filters as `key=value` pairs for an error message.
pub fn format_metadata_filters(filters: &[MetadataFilter]) -> String {
    filters
        .iter()
        .map(|filter| {
            [
                filter.key.as_str(),
                LABEL_ARGUMENT_SEPARATOR,
                filter.value.as_str(),
            ]
            .concat()
        })
        .collect::<Vec<_>>()
        .join(OUTPUT_FIELD_SEPARATOR)
}

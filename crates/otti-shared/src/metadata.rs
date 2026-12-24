//! Shared label and metadata key validation and metadata filter parsing.

use std::collections::{BTreeMap, BTreeSet};

use otti_api::constant::{LABEL_PREFIX, METADATA_FILTER_PARAMETER_PREFIX};
use otti_api::{MetadataFilter, find_invalid_metadata_key, is_valid_metadata_key};

use crate::constant::{QUERY_KEY_VALUE_SEPARATOR, QUERY_PARAMETER_SEPARATOR};
use crate::query::{decode_query_component, split_query_pair};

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
pub fn validate_label_keys(labels: &BTreeMap<String, String>) -> Result<(), MetadataError> {
    for key in labels.keys() {
        if !key.starts_with(LABEL_PREFIX) {
            return Err(MetadataError::InvalidLabelKey {
                key: key.clone(),
                prefix: LABEL_PREFIX,
            });
        }
    }
    Ok(())
}

/// Validates that every metadata key is non-empty and not whitespace-only.
pub fn validate_metadata_keys(metadata: &BTreeMap<String, String>) -> Result<(), MetadataError> {
    match find_invalid_metadata_key(metadata.keys().map(String::as_str)) {
        Some(key) => Err(MetadataError::InvalidMetadataKey {
            key: key.to_owned(),
        }),
        None => Ok(()),
    }
}

/// Parses one `--metadata <key>=<value>` argument.
pub fn parse_metadata_filter_argument(argument: &str) -> Result<MetadataFilter, MetadataError> {
    let Some((key, value)) = argument.split_once(QUERY_KEY_VALUE_SEPARATOR) else {
        return Err(MetadataError::InvalidFilterArgument {
            argument: argument.to_owned(),
        });
    };
    if !is_valid_metadata_key(key) || value.is_empty() {
        return Err(MetadataError::InvalidFilterArgument {
            argument: argument.to_owned(),
        });
    }
    Ok(MetadataFilter {
        key: key.to_owned(),
        value: value.to_owned(),
    })
}

/// Parses repeated `--metadata` arguments, rejecting malformed, empty or
/// duplicate-key filters.
pub fn parse_metadata_filter_arguments(
    arguments: &[String],
) -> Result<Vec<MetadataFilter>, MetadataError> {
    let mut filters = Vec::with_capacity(arguments.len());
    let mut keys = BTreeSet::new();
    for argument in arguments {
        let filter = parse_metadata_filter_argument(argument)?;
        if !keys.insert(filter.key.clone()) {
            return Err(MetadataError::DuplicateFilterKey { key: filter.key });
        }
        filters.push(filter);
    }
    Ok(filters)
}

/// Builds the raw query parameter name/value pairs for metadata filters.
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

/// Parses the `metadata.<key>=<value>` query filters of a raw query string.
pub fn parse_metadata_query_filters(
    raw_query: Option<&str>,
) -> Result<Vec<MetadataFilter>, MetadataError> {
    let Some(raw_query) = raw_query else {
        return Ok(Vec::new());
    };
    let mut filters = Vec::new();
    let mut keys = BTreeSet::new();
    for pair in raw_query.split(QUERY_PARAMETER_SEPARATOR) {
        let (raw_key, raw_value) = split_query_pair(pair);
        let key = match decode_query_component(raw_key) {
            Some(key) => key,
            None if raw_key.starts_with(METADATA_FILTER_PARAMETER_PREFIX) => {
                return Err(MetadataError::InvalidFilterEncoding);
            }
            None => return Err(MetadataError::InvalidQueryEncoding),
        };
        let Some(metadata_key) = key.strip_prefix(METADATA_FILTER_PARAMETER_PREFIX) else {
            continue;
        };
        if !is_valid_metadata_key(metadata_key) {
            return Err(MetadataError::EmptyFilterKey);
        }
        let value =
            decode_query_component(raw_value).ok_or(MetadataError::InvalidFilterEncoding)?;
        if value.is_empty() {
            return Err(MetadataError::EmptyFilterValue);
        }
        let key = metadata_key.to_owned();
        if !keys.insert(key.clone()) {
            return Err(MetadataError::DuplicateFilterKey { key });
        }
        filters.push(MetadataFilter { key, value });
    }
    Ok(filters)
}

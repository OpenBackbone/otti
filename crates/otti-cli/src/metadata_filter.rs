//! Parsing and query encoding of CLI metadata filters.

use otti_shared::metadata::{
    MetadataError, parse_metadata_filter_argument, parse_metadata_filter_arguments,
};

use crate::constant::{
    KEY_VALUE_SEPARATOR, OUTPUT_FIELD_SEPARATOR, USAGE_DUPLICATE_METADATA_FILTER_PREFIX,
    USAGE_INVALID_METADATA_ARGUMENT_PREFIX,
};
use crate::error::CliError;

pub use otti_api::MetadataFilter;
pub use otti_shared::metadata::build_metadata_query_parameters;

fn convert_to_cli_error(error: MetadataError) -> CliError {
    match error {
        MetadataError::InvalidFilterArgument { argument } => {
            CliError::Usage([USAGE_INVALID_METADATA_ARGUMENT_PREFIX, &argument].concat())
        }
        MetadataError::DuplicateFilterKey { key } => {
            CliError::Usage([USAGE_DUPLICATE_METADATA_FILTER_PREFIX, &key].concat())
        }
        other => {
            CliError::Usage([USAGE_INVALID_METADATA_ARGUMENT_PREFIX, &other.to_string()].concat())
        }
    }
}

/// Parses one `--metadata <key>=<value>` argument.
pub fn parse_metadata_filter(argument: &str) -> Result<MetadataFilter, CliError> {
    parse_metadata_filter_argument(argument).map_err(convert_to_cli_error)
}

/// Parses repeated `--metadata` arguments, rejecting malformed, empty or
/// duplicate-key filters.
pub fn parse_cli_metadata_filters(arguments: &[String]) -> Result<Vec<MetadataFilter>, CliError> {
    parse_metadata_filter_arguments(arguments).map_err(convert_to_cli_error)
}

/// Parses repeated `--metadata` arguments under the CLI metadata filter name.
pub use self::parse_cli_metadata_filters as parse_metadata_filters;

/// Formats metadata filters as `key=value` pairs for an error message.
pub fn format_metadata_filters(filters: &[MetadataFilter]) -> String {
    filters
        .iter()
        .map(|filter| {
            [
                filter.key.as_str(),
                KEY_VALUE_SEPARATOR,
                filter.value.as_str(),
            ]
            .concat()
        })
        .collect::<Vec<_>>()
        .join(OUTPUT_FIELD_SEPARATOR)
}

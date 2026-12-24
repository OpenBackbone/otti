//! Reading parameters from the raw URL query string.

use otti_shared::constant::QUERY_PARAMETER_SEPARATOR;
use otti_shared::query::{decode_query_component, split_query_pair};

use crate::constant::PROBLEM_DETAIL_INVALID_QUERY;
use crate::error::ServerError;

/// Builds the `400 invalid_request` problem for a missing or malformed query
/// string.
pub(crate) fn build_invalid_query_error() -> ServerError {
    ServerError::InvalidRequest(PROBLEM_DETAIL_INVALID_QUERY)
}

/// Returns the percent-decoded value of the optional query parameter `name`,
/// or an `invalid_request` problem when it is malformed or repeated.
pub fn get_optional_query_parameter(
    raw_query: Option<&str>,
    name: &str,
) -> Result<Option<String>, ServerError> {
    let Some(raw_query) = raw_query else {
        return Ok(None);
    };
    let mut found = None;
    for pair in raw_query.split(QUERY_PARAMETER_SEPARATOR) {
        let (raw_key, raw_value) = split_query_pair(pair);
        let key = decode_query_component(raw_key).ok_or_else(build_invalid_query_error)?;
        if key != name {
            continue;
        }
        if found.is_some() {
            return Err(build_invalid_query_error());
        }
        let value = decode_query_component(raw_value).ok_or_else(build_invalid_query_error)?;
        found = Some(value);
    }
    Ok(found)
}

/// Returns the percent-decoded value of the required query parameter `name`,
/// or an `invalid_request` problem when it is missing or malformed.
pub fn get_required_query_parameter(
    raw_query: Option<&str>,
    name: &str,
) -> Result<String, ServerError> {
    get_optional_query_parameter(raw_query, name)?.ok_or_else(build_invalid_query_error)
}

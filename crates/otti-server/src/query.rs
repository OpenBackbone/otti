//! Reading parameters from the raw URL query string.

use crate::error::ServerError;

/// Returns the percent-decoded value of the required query parameter `name`,
/// or an `invalid_request` problem when it is missing or malformed.
pub fn get_required_query_parameter(
    raw_query: Option<&str>,
    name: &str,
) -> Result<String, ServerError> {
    let _ = (raw_query, name);
    todo!()
}

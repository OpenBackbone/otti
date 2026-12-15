//! Reading parameters from the raw URL query string.

use crate::constant::{
    EMPTY_QUERY_COMPONENT, PROBLEM_DETAIL_INVALID_QUERY, QUERY_KEY_VALUE_SEPARATOR,
    QUERY_PARAMETER_SEPARATOR, QUERY_PERCENT_ENCODING_DIGITS, QUERY_PERCENT_ENCODING_LENGTH,
    QUERY_PERCENT_ENCODING_PREFIX, QUERY_PERCENT_ENCODING_RADIX, QUERY_SPACE_BYTE,
    QUERY_SPACE_ENCODING,
};
use crate::error::ServerError;

/// Builds the `400 invalid_request` problem for a missing or malformed query
/// string.
fn build_invalid_query_error() -> ServerError {
    ServerError::InvalidRequest(PROBLEM_DETAIL_INVALID_QUERY)
}

/// Decodes two hex digits into one byte.
fn decode_hex_pair(high: u8, low: u8) -> Option<u8> {
    let high = char::from(high).to_digit(QUERY_PERCENT_ENCODING_RADIX)?;
    let low = char::from(low).to_digit(QUERY_PERCENT_ENCODING_RADIX)?;
    u8::try_from(high * QUERY_PERCENT_ENCODING_RADIX + low).ok()
}

/// Decodes one query component: `+` becomes a space and `%XX` escapes become
/// bytes that must form UTF-8.
fn decode_query_component(raw_component: &str) -> Option<String> {
    let bytes = raw_component.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        match byte {
            QUERY_SPACE_ENCODING => {
                decoded.push(QUERY_SPACE_BYTE);
                index += 1;
            }
            QUERY_PERCENT_ENCODING_PREFIX => {
                let digits_start =
                    index + QUERY_PERCENT_ENCODING_LENGTH - QUERY_PERCENT_ENCODING_DIGITS;
                let digits_end = digits_start + QUERY_PERCENT_ENCODING_DIGITS;
                let digits = bytes.get(digits_start..digits_end)?;
                let mut digits = digits.iter().copied();
                let high = digits.next()?;
                let low = digits.next()?;
                decoded.push(decode_hex_pair(high, low)?);
                index += QUERY_PERCENT_ENCODING_LENGTH;
            }
            other => {
                decoded.push(other);
                index += 1;
            }
        }
    }
    String::from_utf8(decoded).ok()
}

/// Returns the percent-decoded value of the required query parameter `name`,
/// or an `invalid_request` problem when it is missing or malformed.
pub fn get_required_query_parameter(
    raw_query: Option<&str>,
    name: &str,
) -> Result<String, ServerError> {
    let raw_query = raw_query.ok_or_else(build_invalid_query_error)?;
    let mut found = None;
    for pair in raw_query.split(QUERY_PARAMETER_SEPARATOR) {
        let (raw_key, raw_value) = pair
            .split_once(QUERY_KEY_VALUE_SEPARATOR)
            .unwrap_or((pair, EMPTY_QUERY_COMPONENT));
        let key = decode_query_component(raw_key).ok_or_else(build_invalid_query_error)?;
        if key != name {
            continue;
        }
        let value = decode_query_component(raw_value).ok_or_else(build_invalid_query_error)?;
        found = Some(value);
    }
    found.ok_or_else(build_invalid_query_error)
}

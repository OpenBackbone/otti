//! Query-string component decoding shared by the server and CLI.

use crate::constant::{
    EMPTY_QUERY_COMPONENT, QUERY_KEY_VALUE_SEPARATOR, QUERY_PERCENT_ENCODING_LENGTH,
    QUERY_PERCENT_ENCODING_PREFIX, QUERY_PERCENT_ENCODING_RADIX, QUERY_SPACE_BYTE,
    QUERY_SPACE_ENCODING,
};

/// Decodes two hex digits into one byte.
fn decode_hex_pair(high: u8, low: u8) -> Option<u8> {
    let high = char::from(high).to_digit(QUERY_PERCENT_ENCODING_RADIX)?;
    let low = char::from(low).to_digit(QUERY_PERCENT_ENCODING_RADIX)?;
    u8::try_from(high * QUERY_PERCENT_ENCODING_RADIX + low).ok()
}

/// Decodes one query component: `+` becomes a space and `%XX` escapes become
/// bytes that must form UTF-8.
pub fn decode_query_component(raw_component: &str) -> Option<String> {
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
                let digits = bytes.get(index + 1..index + QUERY_PERCENT_ENCODING_LENGTH)?;
                let [high, low] = digits else {
                    return None;
                };
                decoded.push(decode_hex_pair(*high, *low)?);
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

/// Splits one raw query pair into its key and value, using an empty value when
/// the pair has no separator.
pub fn split_query_pair(pair: &str) -> (&str, &str) {
    pair.split_once(QUERY_KEY_VALUE_SEPARATOR)
        .unwrap_or((pair, EMPTY_QUERY_COMPONENT))
}

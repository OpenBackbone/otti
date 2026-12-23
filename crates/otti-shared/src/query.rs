//! Query-string component decoding shared by the server and CLI.

/// Decodes one query component: `+` becomes a space and `%XX` escapes become
/// bytes that must form UTF-8.
pub fn decode_query_component(_raw_component: &str) -> Option<String> {
    todo!()
}

/// Splits one raw query pair into its key and value, using an empty value when
/// the pair has no separator.
pub fn split_query_pair(_pair: &str) -> (&str, &str) {
    todo!()
}

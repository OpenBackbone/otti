//! Query component decoding and query pair splitting.

mod common;

use common::constant::*;
use otti_shared::constant::EMPTY_QUERY_COMPONENT;
use otti_shared::query::{decode_query_component, split_query_pair};

#[test]
fn decode_query_component_decodes_plus_and_percent_escapes() {
    assert_eq!(
        decode_query_component(EMPTY_QUERY_COMPONENT),
        Some(EMPTY_QUERY_COMPONENT.to_owned())
    );
    assert_eq!(
        decode_query_component(QUERY_COMPONENT_PLAIN),
        Some(QUERY_COMPONENT_PLAIN.to_owned())
    );
    assert_eq!(
        decode_query_component(QUERY_COMPONENT_ENCODED_PATH),
        Some(QUERY_COMPONENT_DECODED_PATH.to_owned())
    );
    assert_eq!(
        decode_query_component(QUERY_COMPONENT_ENCODED_LOWER_PATH),
        Some(QUERY_COMPONENT_DECODED_PATH.to_owned())
    );
    assert_eq!(
        decode_query_component(QUERY_COMPONENT_ENCODED_SPACE),
        Some(QUERY_COMPONENT_DECODED_SPACE.to_owned())
    );
    assert_eq!(
        decode_query_component(QUERY_COMPONENT_ENCODED_PLUS),
        Some(QUERY_COMPONENT_DECODED_PLUS.to_owned())
    );
    assert_eq!(
        decode_query_component(QUERY_COMPONENT_ENCODED_UTF8),
        Some(QUERY_COMPONENT_DECODED_UTF8.to_owned())
    );
}

#[test]
fn decode_query_component_rejects_invalid_escapes_and_utf8() {
    for raw_component in QUERY_COMPONENT_INVALID_INPUTS {
        assert_eq!(
            decode_query_component(raw_component),
            None,
            "{raw_component}"
        );
    }
}

#[test]
fn split_query_pair_splits_once_or_uses_empty_value() {
    assert_eq!(
        split_query_pair(QUERY_PAIR_KEY_VALUE),
        (QUERY_PAIR_KEY, QUERY_PAIR_VALUE)
    );
    assert_eq!(
        split_query_pair(QUERY_PAIR_KEY),
        (QUERY_PAIR_KEY, EMPTY_QUERY_COMPONENT)
    );
    assert_eq!(
        split_query_pair(QUERY_PAIR_EMPTY_VALUE),
        (QUERY_PAIR_KEY, EMPTY_QUERY_COMPONENT)
    );
    assert_eq!(
        split_query_pair(QUERY_PAIR_KEY_WITH_SEPARATOR_IN_VALUE),
        (QUERY_PAIR_KEY, QUERY_PAIR_VALUE_WITH_SEPARATOR)
    );
    assert_eq!(
        split_query_pair(EMPTY_QUERY_COMPONENT),
        (EMPTY_QUERY_COMPONENT, EMPTY_QUERY_COMPONENT)
    );
}

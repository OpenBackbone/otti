//! Shared label and metadata key validation and metadata filter parsing.

mod common;

use std::collections::BTreeMap;

use common::constant::*;
use otti_api::MetadataFilter;
use otti_api::constant::{LABEL_PREFIX, METADATA_FILTER_PARAMETER_PREFIX};
use otti_shared::constant::EMPTY_QUERY_COMPONENT;
use otti_shared::metadata::{
    MetadataError, build_metadata_query_parameters, parse_metadata_filter_argument,
    parse_metadata_filter_arguments, parse_metadata_query_filters, validate_label_keys,
    validate_metadata_keys,
};

fn build_metadata_test_map(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn build_metadata_test_filter(key: &str, value: &str) -> MetadataFilter {
    MetadataFilter {
        key: key.to_owned(),
        value: value.to_owned(),
    }
}

#[test]
fn validate_label_keys_accepts_prefixed_keys_and_rejects_first_invalid() {
    let valid = build_metadata_test_map(&[(VALID_LABEL_KEY, METADATA_LABEL_VALUE)]);
    assert_eq!(validate_label_keys(&valid), Ok(()));

    let invalid = build_metadata_test_map(&[
        (SECOND_INVALID_LABEL_KEY, METADATA_LABEL_VALUE),
        (INVALID_LABEL_KEY, METADATA_LABEL_VALUE),
    ]);
    assert_eq!(
        validate_label_keys(&invalid),
        Err(MetadataError::InvalidLabelKey {
            key: INVALID_LABEL_KEY.to_owned(),
            prefix: LABEL_PREFIX,
        })
    );
}

#[test]
fn validate_metadata_keys_rejects_empty_and_whitespace_keys() {
    let valid = build_metadata_test_map(&[(METADATA_KEY, METADATA_VALUE)]);
    assert_eq!(validate_metadata_keys(&valid), Ok(()));

    let whitespace = build_metadata_test_map(&[(WHITESPACE_METADATA_TEXT, METADATA_VALUE)]);
    assert_eq!(
        validate_metadata_keys(&whitespace),
        Err(MetadataError::InvalidMetadataKey {
            key: WHITESPACE_METADATA_TEXT.to_owned(),
        })
    );

    let empty_and_whitespace = build_metadata_test_map(&[
        (WHITESPACE_METADATA_TEXT, METADATA_VALUE),
        ("", METADATA_VALUE),
    ]);
    assert_eq!(
        validate_metadata_keys(&empty_and_whitespace),
        Err(MetadataError::InvalidMetadataKey { key: String::new() })
    );
}

#[test]
fn parse_metadata_filter_argument_parses_key_and_value() {
    assert_eq!(
        parse_metadata_filter_argument(METADATA_ARGUMENT),
        Ok(build_metadata_test_filter(METADATA_KEY, METADATA_VALUE))
    );
    assert_eq!(
        parse_metadata_filter_argument(METADATA_EQUALS_ARGUMENT),
        Ok(build_metadata_test_filter(
            METADATA_KEY,
            METADATA_EQUALS_VALUE
        ))
    );
    assert_eq!(
        parse_metadata_filter_argument(METADATA_WHITESPACE_VALUE_ARGUMENT),
        Ok(build_metadata_test_filter(
            METADATA_KEY,
            WHITESPACE_METADATA_TEXT
        ))
    );
}

#[test]
fn parse_metadata_filter_argument_rejects_malformed_arguments() {
    for argument in INVALID_METADATA_ARGUMENTS {
        assert_eq!(
            parse_metadata_filter_argument(argument),
            Err(MetadataError::InvalidFilterArgument {
                argument: argument.to_owned(),
            }),
            "{argument}"
        );
    }
}

#[test]
fn parse_metadata_filter_arguments_preserves_order_and_rejects_duplicates() {
    let arguments = [
        METADATA_ARGUMENT.to_owned(),
        SECOND_METADATA_ARGUMENT.to_owned(),
    ];
    assert_eq!(
        parse_metadata_filter_arguments(&arguments),
        Ok(vec![
            build_metadata_test_filter(METADATA_KEY, METADATA_VALUE),
            build_metadata_test_filter(SECOND_METADATA_KEY, SECOND_METADATA_VALUE),
        ])
    );

    let duplicates = [
        METADATA_ARGUMENT.to_owned(),
        DUPLICATE_METADATA_ARGUMENT.to_owned(),
    ];
    assert_eq!(
        parse_metadata_filter_arguments(&duplicates),
        Err(MetadataError::DuplicateFilterKey {
            key: METADATA_KEY.to_owned(),
        })
    );
}

#[test]
fn build_metadata_query_parameters_prefixes_keys_in_order() {
    let filters = [
        build_metadata_test_filter(METADATA_KEY, METADATA_VALUE),
        build_metadata_test_filter(SECOND_METADATA_KEY, SECOND_METADATA_VALUE),
    ];
    assert_eq!(
        build_metadata_query_parameters(&filters),
        vec![
            (
                [METADATA_FILTER_PARAMETER_PREFIX, METADATA_KEY].concat(),
                METADATA_VALUE.to_owned(),
            ),
            (
                [METADATA_FILTER_PARAMETER_PREFIX, SECOND_METADATA_KEY].concat(),
                SECOND_METADATA_VALUE.to_owned(),
            ),
        ]
    );
}

#[test]
fn parse_metadata_query_filters_returns_empty_without_metadata_parameters() {
    assert_eq!(parse_metadata_query_filters(None), Ok(Vec::new()));
    assert_eq!(
        parse_metadata_query_filters(Some(EMPTY_QUERY_COMPONENT)),
        Ok(Vec::new())
    );
    assert_eq!(
        parse_metadata_query_filters(Some(METADATA_NON_FILTER_QUERY)),
        Ok(Vec::new())
    );
}

#[test]
fn parse_metadata_query_filters_decodes_keys_values_and_order() {
    assert_eq!(
        parse_metadata_query_filters(Some(METADATA_ENCODED_KEY_QUERY)),
        Ok(vec![build_metadata_test_filter(
            METADATA_KEY,
            METADATA_VALUE
        )])
    );
    assert_eq!(
        parse_metadata_query_filters(Some(METADATA_ENCODED_VALUE_QUERY)),
        Ok(vec![build_metadata_test_filter(
            METADATA_KEY,
            METADATA_PATH_VALUE
        )])
    );
    assert_eq!(
        parse_metadata_query_filters(Some(METADATA_MIXED_QUERY)),
        Ok(vec![
            build_metadata_test_filter(METADATA_KEY, METADATA_VALUE),
            build_metadata_test_filter(SECOND_METADATA_KEY, SECOND_METADATA_VALUE),
        ])
    );
}

#[test]
fn parse_metadata_query_filters_rejects_encoding_errors() {
    assert_eq!(
        parse_metadata_query_filters(Some(METADATA_MALFORMED_VALUE_QUERY)),
        Err(MetadataError::InvalidFilterEncoding)
    );
    assert_eq!(
        parse_metadata_query_filters(Some(METADATA_MALFORMED_PREFIXED_KEY_QUERY)),
        Err(MetadataError::InvalidFilterEncoding)
    );
    assert_eq!(
        parse_metadata_query_filters(Some(METADATA_MALFORMED_QUERY_KEY)),
        Err(MetadataError::InvalidQueryEncoding)
    );
    assert_eq!(
        parse_metadata_query_filters(Some(METADATA_MALFORMED_ENCODED_PREFIX_QUERY)),
        Err(MetadataError::InvalidQueryEncoding)
    );
}

#[test]
fn parse_metadata_query_filters_rejects_empty_fields_and_duplicate_keys() {
    for raw_query in [METADATA_EMPTY_KEY_QUERY, METADATA_WHITESPACE_KEY_QUERY] {
        assert_eq!(
            parse_metadata_query_filters(Some(raw_query)),
            Err(MetadataError::EmptyFilterKey),
            "{raw_query}"
        );
    }
    assert_eq!(
        parse_metadata_query_filters(Some(METADATA_EMPTY_VALUE_QUERY)),
        Err(MetadataError::EmptyFilterValue)
    );
    assert_eq!(
        parse_metadata_query_filters(Some(METADATA_DUPLICATE_QUERY)),
        Err(MetadataError::DuplicateFilterKey {
            key: METADATA_KEY.to_owned(),
        })
    );
}

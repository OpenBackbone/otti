//! CLI metadata filter parsing and query parameter encoding.

mod common;

use common::constant::*;
use otti_api::constant::METADATA_FILTER_PARAMETER_PREFIX;
use otti_cli::constant::{
    USAGE_DUPLICATE_METADATA_FILTER_PREFIX, USAGE_INVALID_METADATA_ARGUMENT_PREFIX,
};
use otti_cli::error::CliError;
use otti_cli::metadata_filter::{
    MetadataFilter, build_metadata_query_parameters, parse_metadata_filter, parse_metadata_filters,
};

fn build_expected_parameter(key: &str) -> String {
    [METADATA_FILTER_PARAMETER_PREFIX, key].concat()
}

#[test]
fn parse_metadata_filter_splits_first_separator() {
    let filter =
        parse_metadata_filter(TEST_METADATA_EQUALS_ARGUMENT).expect("valid metadata filter");
    assert_eq!(filter.key, TEST_METADATA_KEY);
    assert_eq!(filter.value, TEST_METADATA_EQUALS_VALUE);
}

#[test]
fn parse_metadata_filter_rejects_malformed_empty_and_whitespace_fields() {
    for argument in [
        TEST_METADATA_KEY,
        EMPTY_KEY_METADATA_ARGUMENT,
        EMPTY_VALUE_METADATA_ARGUMENT,
        WHITESPACE_KEY_METADATA_ARGUMENT,
    ] {
        let error = parse_metadata_filter(argument).expect_err("invalid metadata filter");
        let expected = [USAGE_INVALID_METADATA_ARGUMENT_PREFIX, argument].concat();
        assert!(matches!(error, CliError::Usage(message) if message == expected));
    }
}

#[test]
fn parse_metadata_filters_rejects_duplicate_keys() {
    let arguments = [
        TEST_METADATA_ARGUMENT.to_owned(),
        TEST_METADATA_ARGUMENT.to_owned(),
    ];
    let error = parse_metadata_filters(&arguments).expect_err("duplicate metadata filter");
    let expected = [USAGE_DUPLICATE_METADATA_FILTER_PREFIX, TEST_METADATA_KEY].concat();
    assert!(matches!(error, CliError::Usage(message) if message == expected));
}

#[test]
fn build_metadata_query_parameters_prefixes_keys_in_order() {
    let arguments = [
        TEST_METADATA_ARGUMENT.to_owned(),
        TEST_SECOND_METADATA_ARGUMENT.to_owned(),
    ];
    let filters = parse_metadata_filters(&arguments).expect("valid metadata filters");
    assert_eq!(
        build_metadata_query_parameters(&filters),
        vec![
            (
                build_expected_parameter(TEST_METADATA_KEY),
                TEST_METADATA_VALUE.to_owned(),
            ),
            (
                build_expected_parameter(TEST_SECOND_METADATA_KEY),
                TEST_SECOND_METADATA_VALUE.to_owned(),
            ),
        ]
    );
}

#[test]
fn metadata_filter_struct_round_trips_through_query_parameters() {
    let filter = MetadataFilter {
        key: TEST_METADATA_KEY.to_owned(),
        value: TEST_METADATA_VALUE.to_owned(),
    };
    assert_eq!(
        build_metadata_query_parameters(&[filter]),
        vec![(
            build_expected_parameter(TEST_METADATA_KEY),
            TEST_METADATA_VALUE.to_owned()
        )]
    );
}

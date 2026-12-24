//! CLI metadata filter error mapping.

mod common;

use common::constant::*;
use otti_cli::constant::{
    USAGE_DUPLICATE_METADATA_FILTER_PREFIX, USAGE_INVALID_METADATA_ARGUMENT_PREFIX,
};
use otti_cli::error::CliError;
use otti_cli::metadata_filter::{parse_metadata_filter, parse_metadata_filters};

#[test]
fn parse_metadata_filter_rejects_malformed_empty_and_whitespace_fields() {
    for argument in INVALID_METADATA_ARGUMENTS {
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

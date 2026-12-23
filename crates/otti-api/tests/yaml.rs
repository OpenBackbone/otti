//! Versioned configuration YAML parsing and serialization.

mod common;

use common::constant::*;
use otti_api::{YamlConfigError, parse_versioned_yaml, serialize_yaml};
use otti_test_support::constant::UNSUPPORTED_CONFIG_FORMAT;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TestConfig {
    format: u32,
    name: String,
    count: u32,
}

fn build_yaml_test_config() -> TestConfig {
    TestConfig {
        format: YAML_EXPECTED_FORMAT,
        name: YAML_TEST_NAME.to_owned(),
        count: YAML_TEST_COUNT,
    }
}

#[test]
fn parse_versioned_yaml_accepts_matching_format() {
    let parsed: TestConfig =
        parse_versioned_yaml(YAML_VERSIONED_V1, YAML_EXPECTED_FORMAT).expect("valid config");
    assert_eq!(parsed, build_yaml_test_config());
}

#[test]
fn parse_versioned_yaml_reports_newer_format_before_schema_changes() {
    let error = parse_versioned_yaml::<TestConfig>(YAML_VERSIONED_V2, YAML_EXPECTED_FORMAT)
        .expect_err("newer format");
    assert!(matches!(
        error,
        YamlConfigError::UnsupportedFormat { got, expected }
            if got == UNSUPPORTED_CONFIG_FORMAT && expected == YAML_EXPECTED_FORMAT
    ));
}

#[test]
fn parse_versioned_yaml_rejects_unknown_field() {
    let error =
        parse_versioned_yaml::<TestConfig>(YAML_VERSIONED_UNKNOWN_FIELD, YAML_EXPECTED_FORMAT)
            .expect_err("unknown field");
    assert!(matches!(error, YamlConfigError::Parse(_)));
}

#[test]
fn parse_versioned_yaml_rejects_invalid_schema() {
    let error = parse_versioned_yaml::<TestConfig>(YAML_VERSIONED_INVALID, YAML_EXPECTED_FORMAT)
        .expect_err("invalid schema");
    assert!(matches!(error, YamlConfigError::Parse(_)));
}

#[test]
fn parse_versioned_yaml_requires_format() {
    let error =
        parse_versioned_yaml::<TestConfig>(YAML_VERSIONED_MISSING_FORMAT, YAML_EXPECTED_FORMAT)
            .expect_err("missing format");
    assert!(matches!(error, YamlConfigError::Parse(_)));
}

#[test]
fn serialize_yaml_round_trips_config() {
    let config = build_yaml_test_config();
    let yaml = serialize_yaml(&config).expect("serialize config");
    let parsed: TestConfig =
        parse_versioned_yaml(&yaml, YAML_EXPECTED_FORMAT).expect("parse serialized config");
    assert_eq!(parsed, config);
}

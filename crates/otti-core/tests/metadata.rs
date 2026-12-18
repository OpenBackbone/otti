//! Declared metadata labels and graph metadata extraction.

mod common;

use std::collections::BTreeMap;

use common::constant::*;
use otti_api::constant::{
    AGENT_PLATFORM_METADATA_KEY, DOCKER_IMAGE_METADATA_KEY, METADATA_LABEL_PREFIX,
    PROXY_TRANSPORT_METADATA_KEY,
};
use otti_api::{Report, build_node_metadata};
use otti_core::labels::parse_labels;
use otti_core::rules::RuleId;

fn load_metadata_report() -> Report {
    serde_json::from_str(METADATA_GRAPH_REPORT_JSON).expect("valid metadata graph fixture")
}

#[test]
fn metadata_labels_declare_values_with_producer_precedence() {
    let report = load_metadata_report();
    let metadata = build_node_metadata(&report.subject.metadata, &report.subject.labels);
    assert_eq!(
        metadata
            .get(METADATA_ROLE_KEY)
            .and_then(serde_json::Value::as_str),
        Some(METADATA_ROLE_DECLARED_VALUE)
    );
    assert_ne!(
        metadata
            .get(METADATA_ROLE_KEY)
            .and_then(serde_json::Value::as_str),
        Some(METADATA_ROLE_REPORTED_VALUE)
    );
    assert_eq!(
        metadata.get(AGENT_PLATFORM_METADATA_KEY),
        report.subject.metadata.get(AGENT_PLATFORM_METADATA_KEY)
    );
}

#[test]
fn metadata_labels_add_no_edges_and_flag_empty_key_as_malformed() {
    let report = load_metadata_report();
    let (declarations, violations) = parse_labels(&report.subject.labels);
    assert!(declarations.is_empty());
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].rule, RuleId::LabelMalformed);
    assert_eq!(violations[0].key, METADATA_LABEL_PREFIX);
}

#[test]
fn whitespace_metadata_label_key_is_malformed() {
    let labels = BTreeMap::from([(
        METADATA_WHITESPACE_LABEL_KEY.to_owned(),
        METADATA_ROLE_DECLARED_VALUE.to_owned(),
    )]);
    let (declarations, violations) = parse_labels(&labels);
    assert!(declarations.is_empty());
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].rule, RuleId::LabelMalformed);
    assert_eq!(violations[0].key, METADATA_WHITESPACE_LABEL_KEY);
}

#[test]
fn reserved_metadata_labels_do_not_declare_keys() {
    let report = load_metadata_report();
    let metadata = build_node_metadata(&BTreeMap::new(), &report.subject.labels);
    assert_eq!(metadata.len(), 1);
    assert_eq!(
        metadata
            .get(METADATA_ROLE_KEY)
            .and_then(serde_json::Value::as_str),
        Some(METADATA_ROLE_DECLARED_VALUE)
    );
}

#[test]
fn metadata_key_validation_rejects_empty_and_whitespace() {
    assert!(!otti_api::is_valid_metadata_key(EMPTY_TEXT));
    assert!(!otti_api::is_valid_metadata_key(BLANK_TEXT));
    assert!(otti_api::is_valid_metadata_key(METADATA_ROLE_KEY));
}

#[test]
fn producer_metadata_prefixes_are_reserved() {
    assert!(otti_api::has_reserved_metadata_prefix(
        AGENT_PLATFORM_METADATA_KEY
    ));
    assert!(otti_api::has_reserved_metadata_prefix(
        DOCKER_IMAGE_METADATA_KEY
    ));
    assert!(otti_api::has_reserved_metadata_prefix(
        PROXY_TRANSPORT_METADATA_KEY
    ));
    assert!(!otti_api::has_reserved_metadata_prefix(METADATA_ROLE_KEY));
}

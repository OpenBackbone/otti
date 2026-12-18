//! Declared metadata labels and graph metadata extraction.

mod common;

use common::constant::*;
use otti_api::Report;
use otti_core::graph::build_node_metadata;
use otti_core::labels::parse_labels;
use otti_core::rules::RuleId;

fn load_metadata_report() -> Report {
    serde_json::from_str(METADATA_GRAPH_REPORT_JSON).expect("valid metadata graph fixture")
}

#[test]
fn metadata_labels_declare_values_with_producer_precedence() {
    let report = load_metadata_report();
    let metadata = build_node_metadata(&report.subject);
    assert_eq!(
        metadata.get("role").and_then(serde_json::Value::as_str),
        Some(METADATA_ROLE_DECLARED_VALUE)
    );
    assert_ne!(
        metadata.get("role").and_then(serde_json::Value::as_str),
        Some(METADATA_ROLE_REPORTED_VALUE)
    );
    assert_eq!(
        metadata
            .get(METADATA_AGENT_PLATFORM_KEY)
            .and_then(serde_json::Value::as_str),
        Some(METADATA_AGENT_PLATFORM_VALUE)
    );
}

#[test]
fn metadata_labels_add_no_edges_and_flag_empty_key_as_malformed() {
    let report = load_metadata_report();
    let (declarations, violations) = parse_labels(&report.subject.labels);
    assert!(declarations.is_empty());
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].rule, RuleId::LabelMalformed);
    assert_eq!(violations[0].key, METADATA_EMPTY_LABEL_KEY);
}

//! Declared metadata labels and graph metadata extraction.

mod common;

use std::collections::BTreeMap;

use common::constant::*;
use otti_api::constant::{
    AGENT_PLATFORM_METADATA_KEY, DOCKER_IMAGE_METADATA_KEY, METADATA_LABEL_PREFIX,
    PROXY_TRANSPORT_METADATA_KEY,
};
use otti_api::{Report, ReporterId, Timestamp, build_node_metadata};
use otti_core::config::Config;
use otti_core::graph::build_graph;
use otti_core::labels::parse_labels;
use otti_core::rules::RuleId;
use otti_core::store::Store;

fn load_metadata_report() -> Report {
    serde_json::from_str(METADATA_GRAPH_REPORT_JSON).expect("valid metadata graph fixture")
}

fn build_timestamp(seconds: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + time::Duration::seconds(seconds))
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
fn stored_report_graph_emits_declared_metadata_with_producer_precedence() {
    let report = load_metadata_report();
    let store = Store::open_in_memory().expect("open in-memory store");
    let now = build_timestamp(T0_SECONDS);
    store
        .put_report(
            &ReporterId(METADATA_GRAPH_HOST_NAME.to_owned()),
            &report,
            now,
        )
        .expect("store metadata report");
    let inputs = store.load().expect("load stored inputs");
    let graph = build_graph(
        &inputs,
        now,
        build_timestamp(T_SERVER_BOOT_SECONDS),
        &Config::default(),
    );
    let node = graph
        .nodes
        .iter()
        .find(|node| node.public_id == METADATA_GRAPH_HOST_NAME)
        .expect("stored host node");
    assert_eq!(
        node.metadata
            .get(METADATA_ROLE_KEY)
            .and_then(serde_json::Value::as_str),
        Some(METADATA_ROLE_DECLARED_VALUE)
    );
    assert_ne!(
        node.metadata
            .get(METADATA_ROLE_KEY)
            .and_then(serde_json::Value::as_str),
        Some(METADATA_ROLE_REPORTED_VALUE)
    );
    assert_eq!(
        node.metadata
            .get(AGENT_PLATFORM_METADATA_KEY)
            .and_then(serde_json::Value::as_str),
        Some(METADATA_GRAPH_PRODUCER_VALUE)
    );
    assert_ne!(
        node.metadata
            .get(AGENT_PLATFORM_METADATA_KEY)
            .and_then(serde_json::Value::as_str),
        Some(METADATA_GRAPH_RESERVED_DECLARED_VALUE)
    );
    assert!(!node.metadata.contains_key(EMPTY_TEXT));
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

//! Label parsing, checking and route/edge construction tests.

mod common;

use std::collections::BTreeMap;

use common::constant::*;
use otti_api::{EdgeKind, Graph, NodeId, Report, ReportedNode, ReporterId, Severity, Timestamp};
use otti_core::config::Config;
use otti_core::constant::{
    DEPENDS_ON_LONG_LABEL_PREFIX, HOST_KEY_SUFFIX, LABEL_PREFIX, ROUTE_LABEL_PREFIX,
    RULE_ROUTE_DUPLICATE_HOST, TARGET_KEY_SUFFIX, VIA_KEY_SUFFIX,
};
use otti_core::graph::build_model;
use otti_core::identifiers::build_node_id;
use otti_core::labels::{check_labels, parse_labels};
use otti_core::model::Model;
use otti_core::references::HostContext;
use otti_core::rules::RuleId;
use otti_core::store::{Inputs, StoredReport};

fn build_label_timestamp(seconds: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + time::Duration::seconds(seconds))
}

fn load_host_report() -> Report {
    serde_json::from_str(REPORT_HOST_JSON).expect("valid host report fixture")
}

fn build_inputs(report: Report) -> Inputs {
    Inputs {
        reports: vec![StoredReport {
            reporter: ReporterId(HOST_A.to_owned()),
            report,
            hash: HASH_STORED.to_owned(),
            received_at: build_label_timestamp(T0_SECONDS),
        }],
        leases: Some(Vec::new()),
        links: Vec::new(),
    }
}

fn build_model_from_report(report: Report) -> Model {
    build_model(
        &build_inputs(report),
        build_label_timestamp(T0_SECONDS),
        build_label_timestamp(T_SERVER_BOOT_SECONDS),
        &Config::default(),
    )
}

fn find_child<'a>(report: &'a Report, key: &str) -> &'a ReportedNode {
    report
        .children
        .iter()
        .find(|child| child.key == key)
        .expect("fixture child")
}

fn get_child_mut<'a>(report: &'a mut Report, key: &str) -> &'a mut ReportedNode {
    report
        .children
        .iter_mut()
        .find(|child| child.key == key)
        .expect("fixture child")
}

fn build_depends_on_target_label(alias: &str) -> String {
    format!("{LABEL_PREFIX}{DEPENDS_ON_LONG_LABEL_PREFIX}{alias}{TARGET_KEY_SUFFIX}")
}

fn build_route_label_key(alias: &str, suffix: &str) -> String {
    format!("{LABEL_PREFIX}{ROUTE_LABEL_PREFIX}{alias}{suffix}")
}

fn build_route_labels() -> BTreeMap<String, String> {
    BTreeMap::from([
        (
            build_route_label_key(ROUTE_ALIAS, HOST_KEY_SUFFIX),
            ROUTE_HOST.to_owned(),
        ),
        (
            build_route_label_key(ROUTE_ALIAS, VIA_KEY_SUFFIX),
            ROUTE_VIA_REFERENCE.to_owned(),
        ),
    ])
}

fn build_web_node_id() -> NodeId {
    build_node_id(&ReporterId(HOST_A.to_owned()), Some(HOST_A_WEB_KEY))
}

fn build_host_context(node: Option<NodeId>) -> HostContext {
    HostContext {
        node,
        host: HOST_A.to_owned(),
        group: Some(REFERENCE_GROUP.to_owned()),
    }
}

fn build_route_check_case() -> (BTreeMap<String, String>, Model) {
    let mut report = load_host_report();
    let route_labels = build_route_labels();
    get_child_mut(&mut report, HOST_A_WEB_KEY).labels = route_labels.clone();
    let model = build_model_from_report(report);
    (route_labels, model)
}

fn expect_single_malformed(labels: &BTreeMap<String, String>, expected_key: &str) {
    let (declarations, violations) = parse_labels(labels);
    assert!(declarations.is_empty());
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].rule, RuleId::LabelMalformed);
    assert_eq!(violations[0].key, expected_key);
}

fn has_edge(graph: &Graph, from: &NodeId, to: &NodeId, kind: EdgeKind) -> bool {
    graph
        .edges
        .iter()
        .any(|edge| &edge.from == from && &edge.to == to && edge.kind == kind)
}

#[test]
fn parse_labels_reports_orphan_depends_on_note_as_malformed() {
    let labels = BTreeMap::from([(
        ORPHAN_NOTE_LABEL_KEY.to_owned(),
        LABEL_NOTE_VALUE.to_owned(),
    )]);
    expect_single_malformed(&labels, ORPHAN_NOTE_LABEL_KEY);
}

#[test]
fn parse_labels_reports_orphan_route_via_as_malformed() {
    let labels = BTreeMap::from([(
        ORPHAN_VIA_LABEL_KEY.to_owned(),
        ROUTE_VIA_REFERENCE.to_owned(),
    )]);
    expect_single_malformed(&labels, ORPHAN_VIA_LABEL_KEY);
}

#[test]
fn parse_labels_accepts_aliases_at_length_boundary_and_with_digits_hyphens() {
    for alias in [
        LABEL_ALIAS_MAXIMUM_LENGTH,
        LABEL_ALIAS_WITH_DIGIT_AND_HYPHEN,
    ] {
        let key = build_depends_on_target_label(alias);
        let labels = BTreeMap::from([(key, REFERENCE_LOCAL_NAME.to_owned())]);
        let (declarations, violations) = parse_labels(&labels);
        assert!(violations.is_empty(), "{alias}");
        assert_eq!(declarations.len(), 1, "{alias}");
    }
}

#[test]
fn parse_labels_rejects_aliases_over_maximum_or_with_invalid_characters() {
    for alias in [LABEL_ALIAS_OVER_MAXIMUM_LENGTH, LABEL_ALIAS_WITH_UNDERSCORE] {
        let key = build_depends_on_target_label(alias);
        let labels = BTreeMap::from([(key.clone(), REFERENCE_LOCAL_NAME.to_owned())]);
        expect_single_malformed(&labels, &key);
    }
}

#[test]
fn depends_on_replaces_only_targeted_startup_edge() {
    let mut report = load_host_report();
    let database_child = find_child(&report, HOST_A_DB_KEY).clone();
    let database_name = database_child.name.clone();
    let mut cache_child = database_child;
    cache_child.key = HOST_A_CACHE_KEY.to_owned();
    cache_child.name = HOST_A_CACHE_NAME.to_owned();
    report.children.push(cache_child);
    get_child_mut(&mut report, HOST_A_WEB_KEY).starts_after =
        vec![database_name, HOST_A_CACHE_NAME.to_owned()];

    let graph = build_model_from_report(report).convert_to_wire();
    let reporter = ReporterId(HOST_A.to_owned());
    let web_id = build_node_id(&reporter, Some(HOST_A_WEB_KEY));
    let database_id = build_node_id(&reporter, Some(HOST_A_DB_KEY));
    let cache_id = build_node_id(&reporter, Some(HOST_A_CACHE_KEY));

    assert!(has_edge(&graph, &web_id, &database_id, EdgeKind::DependsOn));
    assert!(!has_edge(&graph, &web_id, &database_id, EdgeKind::Startup));
    assert!(has_edge(&graph, &web_id, &cache_id, EdgeKind::Startup));
    assert!(!has_edge(&graph, &web_id, &cache_id, EdgeKind::DependsOn));
}

#[test]
fn check_labels_reports_existing_model_route_host_duplicate() {
    let (route_labels, model) = build_route_check_case();
    let violations = check_labels(
        &route_labels,
        &build_host_context(None),
        &model,
        &Config::default(),
    );

    assert_eq!(violations.len(), 1);
    let violation = &violations[0];
    let expected_key = build_route_label_key(ROUTE_ALIAS, HOST_KEY_SUFFIX);
    assert_eq!(violation.rule, RULE_ROUTE_DUPLICATE_HOST);
    assert_eq!(violation.severity, Severity::Error);
    assert_eq!(violation.node, None);
    assert_eq!(violation.key.as_deref(), Some(expected_key.as_str()));
    assert_eq!(violation.value.as_deref(), Some(ROUTE_HOST));
    assert_eq!(violation.candidates, vec![build_web_node_id().0]);
}

#[test]
fn check_labels_ignores_route_host_owned_by_candidate_node() {
    let (route_labels, model) = build_route_check_case();
    let violations = check_labels(
        &route_labels,
        &build_host_context(Some(build_web_node_id())),
        &model,
        &Config::default(),
    );

    assert!(violations.is_empty());
}

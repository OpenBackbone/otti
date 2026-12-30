//! Label parsing, checking and route/edge construction tests.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::build_timestamp;
use common::constant::*;
use otti_api::constant::{METADATA_LABEL_PREFIX, NODE_KIND_ROUTE, NODE_KIND_VM};
use otti_api::{
    EdgeKind, Graph, IdentityKey, NodeId, REPORT_FORMAT, Report, ReportedNode, ReporterId, Severity,
};
use otti_core::config::Config;
use otti_core::constant::{
    DEPENDS_ON_LONG_LABEL_PREFIX, HOST_KEY_SUFFIX, LABEL_PREFIX, ROUTE_LABEL_PREFIX,
    RULE_LABEL_UNKNOWN_KEY, RULE_ROUTE_DUPLICATE_HOST, TARGET_KEY_SUFFIX, VIA_KEY_SUFFIX,
};
use otti_core::graph::build_model;
use otti_core::identifiers::{build_child_public_id, build_node_id};
use otti_core::labels::{check_labels, parse_labels};
use otti_core::model::Model;
use otti_core::references::HostContext;
use otti_core::rules::RuleId;
use otti_core::store::{Inputs, StoredReport};
use serde_json::Value;
use uuid::Uuid;

fn load_host_report() -> Report {
    serde_json::from_str(REPORT_HOST_JSON).expect("valid host report fixture")
}

fn build_inputs(report: Report) -> Inputs {
    Inputs {
        reports: vec![StoredReport {
            reporter: ReporterId(HOST_A.to_owned()),
            report,
            hash: HASH_STORED.to_owned(),
            received_at: build_timestamp(T0_SECONDS),
        }],
        leases: Some(Vec::new()),
        links: Vec::new(),
    }
}

fn build_model_from_report(report: Report) -> Model {
    build_model(
        &build_inputs(report),
        build_timestamp(T0_SECONDS),
        build_timestamp(T_SERVER_BOOT_SECONDS),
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

/// Adds a cache sibling to `report` and returns the database child's name.
fn add_cache_sibling(report: &mut Report) -> String {
    let database_child = find_child(report, HOST_A_DB_KEY).clone();
    let database_name = database_child.name.clone();
    let mut cache_child = database_child;
    cache_child.key = HOST_A_CACHE_KEY.to_owned();
    cache_child.name = HOST_A_CACHE_NAME.to_owned();
    report.children.push(cache_child);
    database_name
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
    let database_name = add_cache_sibling(&mut report);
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

/// Builds the metadata reported by the merged subject.
fn build_merged_subject_metadata() -> BTreeMap<String, Value> {
    BTreeMap::from([
        (
            MERGED_SHARED_METADATA_KEY.to_owned(),
            Value::from(MERGED_SUBJECT_SHARED_VALUE),
        ),
        (
            MERGED_SUBJECT_METADATA_KEY.to_owned(),
            Value::from(MERGED_SUBJECT_METADATA_VALUE),
        ),
    ])
}

/// Builds the VM subject report that merges with the host child.
fn build_merged_subject_report() -> Report {
    Report {
        format: REPORT_FORMAT,
        instance_id: Uuid::from_u128(SYNTHETIC_INSTANCE_ID),
        sequence: REPORT_SEQUENCE,
        sent_at: build_timestamp(T0_SECONDS),
        ttl_seconds: None,
        identity_weak: false,
        subject: ReportedNode {
            key: VM_A1.to_owned(),
            kind: NODE_KIND_VM.to_owned(),
            name: VM_A1.to_owned(),
            group: None,
            liveness: build_liveness(),
            identity_keys: vec![IdentityKey::Serial(MERGED_VM_SERIAL.to_owned())],
            starts_after: Vec::new(),
            labels: BTreeMap::new(),
            metadata: build_merged_subject_metadata(),
        },
        children: Vec::new(),
    }
}

/// Builds the metadata reported by the merged host child.
fn build_merged_child_metadata() -> BTreeMap<String, Value> {
    BTreeMap::from([
        (
            MERGED_CHILD_METADATA_KEY.to_owned(),
            Value::from(MERGED_CHILD_METADATA_VALUE),
        ),
        (
            MERGED_SHARED_METADATA_KEY.to_owned(),
            Value::from(MERGED_CHILD_SHARED_VALUE),
        ),
    ])
}

/// Builds the labels declared by the merged host child.
fn build_merged_child_labels(database_name: &str) -> BTreeMap<String, String> {
    let role_label_key = format!("{METADATA_LABEL_PREFIX}{METADATA_ROLE_KEY}");
    BTreeMap::from([
        (
            build_depends_on_target_label(MERGED_DEPENDS_ON_ALIAS),
            database_name.to_owned(),
        ),
        (
            build_route_label_key(ROUTE_ALIAS, HOST_KEY_SUFFIX),
            MERGED_ROUTE_HOST.to_owned(),
        ),
        (
            build_route_label_key(ROUTE_ALIAS, VIA_KEY_SUFFIX),
            HOST_A_CACHE_NAME.to_owned(),
        ),
        (role_label_key, MERGED_CHILD_ROLE.to_owned()),
        (
            MERGED_UNKNOWN_LABEL_KEY.to_owned(),
            MERGED_UNKNOWN_LABEL_VALUE.to_owned(),
        ),
    ])
}

/// Builds the host report whose VM child merges with the VM subject.
fn build_merged_host_report() -> Report {
    let mut report = load_host_report();
    let database_name = add_cache_sibling(&mut report);
    get_child_mut(&mut report, HOST_A_DB_KEY).starts_after = vec![VM_A1.to_owned()];
    let merged_child = get_child_mut(&mut report, HOST_A_VM_KEY);
    merged_child.group = Some(REFERENCE_GROUP.to_owned());
    merged_child.identity_keys = vec![IdentityKey::Serial(MERGED_VM_SERIAL.to_owned())];
    merged_child.starts_after = vec![database_name.clone(), HOST_A_CACHE_NAME.to_owned()];
    merged_child.labels = build_merged_child_labels(&database_name);
    merged_child.metadata = build_merged_child_metadata();
    report
}

/// Builds the stored host and subject reports for the merge test.
fn build_merged_inputs() -> Inputs {
    let received_at = build_timestamp(T0_SECONDS);
    Inputs {
        reports: vec![
            StoredReport {
                reporter: ReporterId(HOST_A.to_owned()),
                report: build_merged_host_report(),
                hash: HASH_STORED.to_owned(),
                received_at,
            },
            StoredReport {
                reporter: ReporterId(VM_A1.to_owned()),
                report: build_merged_subject_report(),
                hash: HASH_STORED.to_owned(),
                received_at,
            },
        ],
        leases: Some(Vec::new()),
        links: Vec::new(),
    }
}

/// Builds the wire graph for the merged host-child test inputs.
fn build_merged_graph() -> Graph {
    build_model(
        &build_merged_inputs(),
        build_timestamp(T0_SECONDS),
        build_timestamp(T_SERVER_BOOT_SECONDS),
        &Config::default(),
    )
    .convert_to_wire()
}

/// Asserts the child node is removed and its alias and metadata live on the subject.
fn assert_merged_child_node(graph: &Graph, subject_id: &NodeId, removed_child_id: &NodeId) {
    assert!(!graph.nodes.iter().any(|node| &node.id == removed_child_id));
    let merged_node = graph
        .nodes
        .iter()
        .find(|node| &node.id == subject_id)
        .expect("merged subject node");
    let expected_alias = build_child_public_id(HOST_A, Some(REFERENCE_GROUP), VM_A1);
    assert!(merged_node.aliases.contains(&expected_alias));
    let expected_keys = BTreeSet::from([
        MERGED_CHILD_METADATA_KEY,
        MERGED_SHARED_METADATA_KEY,
        MERGED_SUBJECT_METADATA_KEY,
        METADATA_ROLE_KEY,
    ]);
    let actual_keys: BTreeSet<&str> = merged_node.metadata.keys().map(String::as_str).collect();
    assert_eq!(actual_keys, expected_keys);
    for (key, expected) in [
        (MERGED_CHILD_METADATA_KEY, MERGED_CHILD_METADATA_VALUE),
        (MERGED_SHARED_METADATA_KEY, MERGED_SUBJECT_SHARED_VALUE),
        (MERGED_SUBJECT_METADATA_KEY, MERGED_SUBJECT_METADATA_VALUE),
        (METADATA_ROLE_KEY, MERGED_CHILD_ROLE),
    ] {
        assert_eq!(
            merged_node.metadata.get(key).and_then(Value::as_str),
            Some(expected),
            "{key}"
        );
    }
}

/// Asserts merged child startup and label-derived edges reach the subject.
fn assert_merged_child_edges(
    graph: &Graph,
    subject_id: &NodeId,
    database_id: &NodeId,
    cache_id: &NodeId,
) {
    assert!(has_edge(graph, database_id, subject_id, EdgeKind::Startup));
    assert!(has_edge(graph, subject_id, cache_id, EdgeKind::Startup));
    assert!(has_edge(
        graph,
        subject_id,
        database_id,
        EdgeKind::DependsOn
    ));
    assert!(!has_edge(graph, subject_id, database_id, EdgeKind::Startup));
    let route_node = graph
        .nodes
        .iter()
        .find(|node| node.kind == NODE_KIND_ROUTE && node.public_id == MERGED_ROUTE_HOST)
        .expect("merged child route node");
    assert!(has_edge(
        graph,
        &route_node.id,
        subject_id,
        EdgeKind::RouteDestination
    ));
    assert!(has_edge(
        graph,
        &route_node.id,
        cache_id,
        EdgeKind::RouteVia
    ));
}

/// Asserts the merged child's unknown-key violation points at the subject.
fn assert_merged_child_violation(graph: &Graph, subject_id: &NodeId) {
    let unknown_key_violations: Vec<_> = graph
        .violations
        .iter()
        .filter(|violation| violation.key.as_deref() == Some(MERGED_UNKNOWN_LABEL_KEY))
        .collect();
    assert_eq!(unknown_key_violations.len(), 1);
    let violation = unknown_key_violations[0];
    assert_eq!(violation.rule, RULE_LABEL_UNKNOWN_KEY);
    assert_eq!(violation.node.as_ref(), Some(subject_id));
    assert_eq!(violation.value.as_deref(), Some(MERGED_UNKNOWN_LABEL_VALUE));
}

#[test]
fn merged_host_child_preserves_metadata_startup_and_label_effects() {
    let graph = build_merged_graph();
    let host_reporter = ReporterId(HOST_A.to_owned());
    let subject_id = build_node_id(&ReporterId(VM_A1.to_owned()), None);
    let removed_child_id = build_node_id(&host_reporter, Some(HOST_A_VM_KEY));
    let database_id = build_node_id(&host_reporter, Some(HOST_A_DB_KEY));
    let cache_id = build_node_id(&host_reporter, Some(HOST_A_CACHE_KEY));

    assert_merged_child_node(&graph, &subject_id, &removed_child_id);
    assert_merged_child_edges(&graph, &subject_id, &database_id, &cache_id);
    assert_merged_child_violation(&graph, &subject_id);
}

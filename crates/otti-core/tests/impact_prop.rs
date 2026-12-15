//! Property test for impact traversal on random graphs with cycles.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::constant::*;
use otti_api::constant::{NODE_KIND_MACHINE, NODE_KIND_SERVICE};
use otti_api::{Liveness, REPORT_FORMAT, Report, ReportedNode, ReporterId, Timestamp};
use otti_core::config::Config;
use otti_core::graph::build_model;
use otti_core::query::compute_impact;
use otti_core::store::{Inputs, Lease, LeaseFlag, StoredReport};
use proptest::prelude::*;
use proptest::test_runner::Config as ProptestConfig;
use uuid::Uuid;

/// A random dependency graph: number of services and `(from, to)` edges,
/// where `from` depends on `to`.
type RandomGraph = (usize, Vec<(usize, usize)>);

/// Returns the timestamp at `seconds` since the Unix epoch.
fn build_timestamp(seconds: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + time::Duration::seconds(seconds))
}

/// Returns the name of service `index` in a generated graph.
fn format_service_name(index: usize) -> String {
    format!("{SYNTHETIC_SERVICE_NAME_PREFIX}{index}")
}

/// Returns the running-single-instance liveness of a generated node.
fn build_liveness() -> Liveness {
    Liveness {
        running: true,
        replicas: SINGLE_REPLICA_COUNT,
        running_replicas: SINGLE_REPLICA_COUNT,
    }
}

/// Generates a random dependency graph within the property-test bounds.
fn generate_random_dependency_graph() -> BoxedStrategy<RandomGraph> {
    (1..=PROPTEST_MAX_NODES)
        .prop_flat_map(|node_count| {
            let edge = (0..node_count, 0..node_count);
            prop::collection::vec(edge, 0..=PROPTEST_MAX_EDGES)
                .prop_map(move |edges| (node_count, edges))
        })
        .boxed()
}

/// Builds one generated service node with its startup dependencies.
fn build_service_node(index: usize, edges: &[(usize, usize)]) -> ReportedNode {
    let name = format_service_name(index);
    let starts_after = edges
        .iter()
        .filter(|(from, _)| *from == index)
        .map(|(_, to)| format_service_name(*to))
        .collect();
    ReportedNode {
        key: name.clone(),
        kind: NODE_KIND_SERVICE.to_owned(),
        name,
        group: None,
        liveness: build_liveness(),
        identity_keys: Vec::new(),
        starts_after,
        labels: BTreeMap::new(),
        metadata: BTreeMap::new(),
    }
}

/// Builds the subject node of a generated host report.
fn build_subject() -> ReportedNode {
    ReportedNode {
        key: HOST_A.to_owned(),
        kind: NODE_KIND_MACHINE.to_owned(),
        name: HOST_A.to_owned(),
        group: None,
        liveness: build_liveness(),
        identity_keys: Vec::new(),
        starts_after: Vec::new(),
        labels: BTreeMap::new(),
        metadata: BTreeMap::new(),
    }
}

/// Converts a random dependency graph into host report inputs.
fn build_dependency_inputs(graph: &RandomGraph) -> Inputs {
    let (node_count, edges) = graph;
    let now = build_timestamp(T0_SECONDS);
    let children = (0..*node_count)
        .map(|index| build_service_node(index, edges))
        .collect();
    let report = Report {
        format: REPORT_FORMAT,
        instance_id: Uuid::from_u128(SYNTHETIC_INSTANCE_ID),
        sequence: REPORT_SEQUENCE,
        sent_at: now,
        ttl_seconds: None,
        identity_weak: false,
        subject: build_subject(),
        children,
    };
    let reporter = ReporterId(HOST_A.to_owned());
    Inputs {
        reports: vec![StoredReport {
            reporter: reporter.clone(),
            report,
            hash: HASH_STORED.to_owned(),
            received_at: now,
        }],
        leases: Some(vec![Lease {
            reporter,
            instance_id: Uuid::from_u128(SYNTHETIC_INSTANCE_ID),
            last_seen_at: now,
            last_sent_at: now,
            flag: LeaseFlag::None,
        }]),
        links: Vec::new(),
    }
}

/// Checks that impact traversal terminates and returns no duplicate entries.
fn check_impact_property(graph: RandomGraph) {
    let inputs = build_dependency_inputs(&graph);
    let model = build_model(
        &inputs,
        build_timestamp(T0_SECONDS),
        build_timestamp(T_SERVER_BOOT_SECONDS),
        &Config::default(),
    );
    let public_ids: Vec<String> = model
        .get_graph()
        .node_weights()
        .map(|node| node.public_id.clone())
        .collect();
    for query in public_ids {
        let outcome = compute_impact(&model, &query).expect("unique public ID");
        let mut seen = BTreeSet::new();
        for entry in outcome.entries {
            assert!(
                seen.insert(entry.node.clone()),
                "duplicate impacted node {}",
                entry.node.0
            );
            assert_eq!(
                entry.path.last().map(|step| &step.node),
                Some(&entry.node),
                "path must end at the impacted node"
            );
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPTEST_CASES,
        timeout: PROPTEST_TIMEOUT_MILLISECONDS,
        ..ProptestConfig::default()
    })]

    /// Every impacted node appears at most once and every traversal finishes.
    #[test]
    fn impact_has_no_duplicates_and_terminates(graph in generate_random_dependency_graph()) {
        check_impact_property(graph);
    }
}

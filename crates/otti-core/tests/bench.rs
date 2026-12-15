//! Release benchmark for `build_graph` on a synthetic 1,000-node input.

mod common;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use common::constant::*;
use otti_api::constant::{NODE_KIND_MACHINE, NODE_KIND_SERVICE};
use otti_api::{Liveness, REPORT_FORMAT, Report, ReportedNode, ReporterId, Timestamp};
use otti_core::config::Config;
use otti_core::constant::BUILD_GRAPH_BUDGET_MILLISECONDS;
use otti_core::graph::build_graph;
use otti_core::store::{Inputs, Lease, LeaseFlag, StoredReport};
use uuid::Uuid;

/// Returns the name of benchmark child `index`.
fn format_child_name(index: usize) -> String {
    format!("{SYNTHETIC_SERVICE_NAME_PREFIX}{index}")
}

/// Returns the running-single-instance liveness of a benchmark node.
fn build_liveness() -> Liveness {
    Liveness {
        running: true,
        replicas: SINGLE_REPLICA_COUNT,
        running_replicas: SINGLE_REPLICA_COUNT,
    }
}

/// Builds the subject node of the benchmark host report.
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

/// Builds one benchmark child node, chained to start after the previous child.
fn build_child(index: usize) -> ReportedNode {
    let name = format_child_name(index);
    let starts_after = match index {
        0 => Vec::new(),
        _ => vec![format_child_name(index - 1)],
    };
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

/// Builds the deterministic synthetic benchmark input.
fn build_synthetic_inputs() -> Inputs {
    let now = build_timestamp(T0_SECONDS);
    let children = (0..BENCHMARK_NODE_COUNT - 1).map(build_child).collect();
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

/// Returns the timestamp at `seconds` since the Unix epoch.
fn build_timestamp(seconds: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + time::Duration::seconds(seconds))
}

/// Measures the fastest `build_graph` run over the benchmark inputs.
fn measure_min_build_time(
    inputs: &Inputs,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> Duration {
    let mut fastest = Duration::MAX;
    for _ in 0..BENCHMARK_RUNS {
        let started = Instant::now();
        let _ = build_graph(inputs, now, server_boot, config);
        fastest = fastest.min(started.elapsed());
    }
    fastest
}

/// Fails when `build_graph` on 1,000 nodes exceeds the release budget.
#[test]
#[ignore]
fn build_graph_1000_nodes_under_budget() {
    let inputs = build_synthetic_inputs();
    let now = build_timestamp(T0_SECONDS);
    let server_boot = build_timestamp(T_SERVER_BOOT_SECONDS);
    let config = Config::default();
    let graph = build_graph(&inputs, now, server_boot, &config);
    assert_eq!(graph.nodes.len(), BENCHMARK_NODE_COUNT);
    let elapsed = measure_min_build_time(&inputs, now, server_boot, &config);
    assert!(
        elapsed <= Duration::from_millis(BUILD_GRAPH_BUDGET_MILLISECONDS),
        "build_graph took {elapsed:?}, budget {BUILD_GRAPH_BUDGET_MILLISECONDS} ms"
    );
}

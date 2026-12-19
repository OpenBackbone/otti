//! Self subject node and native service node fields.

mod common;

use std::collections::BTreeMap;

use common::build_test_agent_config;
use common::build_test_identity;
use common::build_test_self_node;
use common::constant::*;
use common::get_expected_platform;
use otti_agent::config::NativeServiceConfig;
use otti_agent::constant::{AGENT_PLATFORM_METADATA_KEY, NATIVE_SERVICE_KEY_PREFIX};
use otti_agent::native_service::{NativeServiceCollector, NativeServiceNode};
use otti_agent::self_node::SelfNode;
use otti_api::constant::NODE_KIND_SERVICE;
use otti_api::{Collector, IdentityKey, Liveness, ObservedNode};

#[test]
fn self_node_has_platform_metadata_identity_and_labels() {
    let directory = tempfile::tempdir().expect("temp dir");
    let config = build_test_agent_config(directory.path().to_path_buf());
    let identity = build_test_identity();
    let node = SelfNode::from_config(&config, &identity);
    assert_eq!(node.get_key(), TEST_AGENT_NAME);
    assert_eq!(node.get_name(), TEST_AGENT_NAME);
    assert_eq!(node.get_kind(), otti_api::constant::NODE_KIND_MACHINE);
    assert_eq!(
        node.get_liveness(),
        Liveness {
            running: true,
            replicas: 1,
            running_replicas: 1,
        }
    );
    assert_eq!(
        node.get_labels().get(TEST_LABEL_KEY).map(String::as_str),
        Some(TEST_LABEL_VALUE)
    );
    assert_eq!(
        node.get_identity_keys(),
        vec![IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned())]
    );
    assert_eq!(
        node.get_metadata()
            .get(AGENT_PLATFORM_METADATA_KEY)
            .and_then(serde_json::Value::as_str),
        Some(get_expected_platform())
    );
}

#[test]
fn self_node_reports_declared_metadata_with_platform() {
    let directory = tempfile::tempdir().expect("temp dir");
    let mut config = build_test_agent_config(directory.path().to_path_buf());
    config.metadata.insert(
        TEST_SUBJECT_METADATA_KEY.to_owned(),
        TEST_SUBJECT_METADATA_VALUE.to_owned(),
    );
    let identity = build_test_identity();
    let node = SelfNode::from_config(&config, &identity);
    let metadata = node.get_metadata();
    assert_eq!(
        metadata
            .get(TEST_SUBJECT_METADATA_KEY)
            .and_then(serde_json::Value::as_str),
        Some(TEST_SUBJECT_METADATA_VALUE)
    );
    assert_eq!(
        metadata
            .get(AGENT_PLATFORM_METADATA_KEY)
            .and_then(serde_json::Value::as_str),
        Some(get_expected_platform())
    );
}

#[test]
fn self_node_producer_platform_wins_over_declared_metadata() {
    let directory = tempfile::tempdir().expect("temp dir");
    let mut config = build_test_agent_config(directory.path().to_path_buf());
    config.metadata.insert(
        AGENT_PLATFORM_METADATA_KEY.to_owned(),
        TEST_DECLARED_PLATFORM_OVERRIDE.to_owned(),
    );
    let identity = build_test_identity();
    let node = SelfNode::from_config(&config, &identity);
    assert_eq!(
        node.get_metadata()
            .get(AGENT_PLATFORM_METADATA_KEY)
            .and_then(serde_json::Value::as_str),
        Some(get_expected_platform())
    );
}

#[test]
fn native_service_node_ignores_reserved_declared_metadata() {
    let metadata = BTreeMap::from([(
        AGENT_PLATFORM_METADATA_KEY.to_owned(),
        TEST_DECLARED_PLATFORM_OVERRIDE.to_owned(),
    )]);
    let node = NativeServiceNode {
        name: TEST_NATIVE_SERVICE_NAME.to_owned(),
        labels: BTreeMap::new(),
        metadata,
    };
    assert!(node.get_metadata().is_empty());
}

#[test]
fn native_service_node_reports_declared_metadata() {
    let metadata = BTreeMap::from([(
        TEST_NATIVE_SERVICE_METADATA_KEY.to_owned(),
        TEST_NATIVE_SERVICE_METADATA_VALUE.to_owned(),
    )]);
    let node = NativeServiceNode {
        name: TEST_NATIVE_SERVICE_NAME.to_owned(),
        labels: BTreeMap::new(),
        metadata,
    };
    assert_eq!(
        node.get_metadata()
            .get(TEST_NATIVE_SERVICE_METADATA_KEY)
            .and_then(serde_json::Value::as_str),
        Some(TEST_NATIVE_SERVICE_METADATA_VALUE)
    );
}

#[test]
fn native_service_node_has_service_key_kind_and_running_liveness() {
    let labels = BTreeMap::from([(
        TEST_NATIVE_SERVICE_LABEL_KEY.to_owned(),
        TEST_NATIVE_SERVICE_LABEL_VALUE.to_owned(),
    )]);
    let node = NativeServiceNode {
        name: TEST_NATIVE_SERVICE_NAME.to_owned(),
        labels: labels.clone(),
        metadata: BTreeMap::new(),
    };
    let expected_key = format!("{NATIVE_SERVICE_KEY_PREFIX}{TEST_NATIVE_SERVICE_NAME}");
    assert_eq!(node.get_key(), expected_key);
    assert_eq!(node.get_kind(), NODE_KIND_SERVICE);
    assert_eq!(node.get_name(), TEST_NATIVE_SERVICE_NAME);
    assert_eq!(
        node.get_liveness(),
        Liveness {
            running: true,
            replicas: 1,
            running_replicas: 1,
        }
    );
    assert_eq!(node.get_labels(), labels);
}

#[test]
fn native_service_collector_orders_children_by_key() {
    let services = vec![
        NativeServiceConfig {
            name: TEST_NATIVE_SERVICE_NAMES[1].to_owned(),
            labels: BTreeMap::new(),
            metadata: BTreeMap::new(),
        },
        NativeServiceConfig {
            name: TEST_NATIVE_SERVICE_NAMES[0].to_owned(),
            labels: BTreeMap::new(),
            metadata: BTreeMap::new(),
        },
    ];
    let collector = NativeServiceCollector::new(services);
    let nodes = collector.collect_nodes().expect("collect services");
    let keys: Vec<String> = nodes.iter().map(|node| node.get_key()).collect();
    let expected_keys: Vec<String> = TEST_NATIVE_SERVICE_NAMES
        .iter()
        .map(|name| format!("{NATIVE_SERVICE_KEY_PREFIX}{name}"))
        .collect();
    assert_eq!(keys, expected_keys);
}

#[test]
fn self_node_fixture_builds_reported_node() {
    let node = build_test_self_node();
    let reported = node.build_reported_node();
    assert_eq!(reported.kind, otti_api::constant::NODE_KIND_MACHINE);
    assert_eq!(
        reported
            .metadata
            .get(AGENT_PLATFORM_METADATA_KEY)
            .and_then(serde_json::Value::as_str),
        Some(get_expected_platform())
    );
}

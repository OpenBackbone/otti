//! Node kinds are trait implementations: two example collectors build nodes
//! without any change to the core.

mod common;

use std::collections::BTreeMap;

use common::constant::*;
use otti_api::constant::{DOCKER_IMAGE_METADATA_KEY, NODE_KIND_CONTAINER, NODE_KIND_MACHINE};
use otti_api::{IdentityKey, Liveness, ObservedNode, ReportedNode};

/// A machine, as the agent on that machine observes it.
struct TestMachine {
    name: String,
    mac_address: String,
}

impl ObservedNode for TestMachine {
    fn get_key(&self) -> String {
        self.name.clone()
    }

    fn get_kind(&self) -> &str {
        NODE_KIND_MACHINE
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn get_liveness(&self) -> Liveness {
        Liveness {
            running: true,
            replicas: 1,
            running_replicas: 1,
        }
    }

    fn get_labels(&self) -> BTreeMap<String, String> {
        BTreeMap::new()
    }

    fn get_identity_keys(&self) -> Vec<IdentityKey> {
        vec![IdentityKey::MacAddress(self.mac_address.clone())]
    }
}

/// One Compose service, as a Docker collector observes it.
struct TestContainer {
    name: String,
    project: String,
    starts_after: Vec<String>,
}

impl ObservedNode for TestContainer {
    fn get_key(&self) -> String {
        self.name.clone()
    }

    fn get_kind(&self) -> &str {
        NODE_KIND_CONTAINER
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn get_group(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn get_liveness(&self) -> Liveness {
        Liveness {
            running: true,
            replicas: CONTAINER_REPLICAS,
            running_replicas: CONTAINER_RUNNING_REPLICAS,
        }
    }

    fn get_labels(&self) -> BTreeMap<String, String> {
        BTreeMap::new()
    }

    fn get_starts_after(&self) -> Vec<String> {
        self.starts_after.clone()
    }

    fn get_metadata(&self) -> BTreeMap<String, serde_json::Value> {
        BTreeMap::from([(
            DOCKER_IMAGE_METADATA_KEY.to_owned(),
            serde_json::json!(CONTAINER_IMAGE),
        )])
    }
}

fn build_machine() -> TestMachine {
    TestMachine {
        name: HOST_A.to_owned(),
        mac_address: HOST_A_MAC_ADDRESS.to_owned(),
    }
}

fn build_container() -> TestContainer {
    TestContainer {
        name: CONTAINER_WEB.to_owned(),
        project: GROUP_APP.to_owned(),
        starts_after: vec![SERVICE_REDIS.to_owned()],
    }
}

#[test]
fn machine_node_carries_every_trait_field() {
    let node = build_machine().build_reported_node();
    assert_eq!(node.key, HOST_A);
    assert_eq!(node.kind, NODE_KIND_MACHINE);
    assert_eq!(node.name, HOST_A);
    assert_eq!(node.group, None);
    assert_eq!(
        node.identity_keys,
        vec![IdentityKey::MacAddress(HOST_A_MAC_ADDRESS.to_owned())]
    );
    assert!(node.labels.is_empty());
    assert!(node.metadata.is_empty());
}

#[test]
fn container_node_keeps_group_start_order_and_metadata() {
    let node = build_container().build_reported_node();
    assert_eq!(node.group.as_deref(), Some(GROUP_APP));
    assert_eq!(node.liveness.running_replicas, CONTAINER_RUNNING_REPLICAS);
    assert_eq!(node.starts_after, vec![SERVICE_REDIS.to_owned()]);
    assert_eq!(node.metadata[DOCKER_IMAGE_METADATA_KEY], CONTAINER_IMAGE);
}

#[test]
fn a_kind_the_api_does_not_name_round_trips() {
    let node: ReportedNode = serde_json::from_str(NODE_ROUTER_JSON).expect("valid node");
    let text = serde_json::to_string(&node).expect("serializes");
    let round_tripped: ReportedNode = serde_json::from_str(&text).expect("valid node");
    assert_eq!(round_tripped, node);
    assert_eq!(node.kind, NODE_KIND_ROUTER);
    assert!(node.identity_keys[0].is_strong());
}

//! Docker container aggregation, fixtures and collector seam.

mod common;

use std::collections::BTreeMap;
use std::path::PathBuf;

use common::build_test_agent_config;
use common::constant::*;
use otti_agent::collectors::{build_collectors, build_docker_event_watchers};
use otti_agent::config::CollectorConfig;
use otti_agent::constant::{
    COMPOSE_PROJECT_LABEL, COMPOSE_SERVICE_LABEL, CONTAINER_KEY_PREFIX, CONTAINER_KEY_SEPARATOR,
    DOCKER_IMAGE_METADATA_KEY,
};
use otti_agent::docker::{
    DockerCollector, DockerContainer, DockerContainerSource, DockerServiceNode,
    aggregate_docker_containers, parse_compose_depends_on,
};
use otti_api::{CollectError, Collector, Liveness, ObservedNode};
use serde_json::from_str;

struct FixtureDockerSource {
    containers: Vec<DockerContainer>,
}

impl DockerContainerSource for FixtureDockerSource {
    fn list_containers(&self) -> Result<Vec<DockerContainer>, CollectError> {
        Ok(self.containers.clone())
    }
}

fn load_fixture_containers() -> Vec<DockerContainer> {
    from_str(DOCKER_CONTAINERS_FIXTURE_JSON).expect("parse Docker containers fixture")
}

fn build_expected_service_key(service: &str) -> String {
    format!("{CONTAINER_KEY_PREFIX}{TEST_COMPOSE_PROJECT}{CONTAINER_KEY_SEPARATOR}{service}")
}

fn build_expected_service_keys() -> Vec<String> {
    TEST_COMPOSE_SERVICE_NAMES
        .iter()
        .map(|service| build_expected_service_key(service))
        .collect()
}

fn find_service_node<'a>(nodes: &'a [DockerServiceNode], service: &str) -> &'a DockerServiceNode {
    nodes
        .iter()
        .find(|node| node.get_name() == service)
        .expect("service node in aggregation")
}

#[test]
fn compose_containers_aggregate_into_sorted_service_nodes() {
    let containers = load_fixture_containers();
    let nodes = aggregate_docker_containers(&containers);
    let keys: Vec<String> = nodes.iter().map(|node| node.get_key()).collect();
    assert_eq!(keys, build_expected_service_keys());
    let names: Vec<&str> = nodes.iter().map(|node| node.get_name()).collect();
    assert_eq!(names, TEST_COMPOSE_SERVICE_NAMES);
    for node in &nodes {
        assert_eq!(node.get_kind(), otti_api::constant::NODE_KIND_CONTAINER);
        assert_eq!(node.get_group(), Some(TEST_COMPOSE_PROJECT));
    }
}

#[test]
fn compose_liveness_counts_running_and_stopped_replicas() {
    let containers = load_fixture_containers();
    let nodes = aggregate_docker_containers(&containers);
    let web = find_service_node(&nodes, TEST_COMPOSE_SERVICE_WEB);
    assert_eq!(
        web.get_liveness(),
        Liveness {
            running: true,
            replicas: 3,
            running_replicas: 2,
        }
    );
    let db = find_service_node(&nodes, TEST_COMPOSE_SERVICE_DB);
    assert_eq!(
        db.get_liveness(),
        Liveness {
            running: true,
            replicas: 1,
            running_replicas: 1,
        }
    );
    let worker = find_service_node(&nodes, TEST_COMPOSE_SERVICE_WORKER);
    assert_eq!(
        worker.get_liveness(),
        Liveness {
            running: false,
            replicas: 1,
            running_replicas: 0,
        }
    );
}

#[test]
fn one_off_and_non_compose_containers_are_excluded() {
    let containers = load_fixture_containers();
    let one_off = containers
        .iter()
        .find(|container| container.id == TEST_DOCKER_ONE_OFF_CONTAINER_ID)
        .expect("one-off fixture container")
        .clone();
    let plain = containers
        .iter()
        .find(|container| container.id == TEST_DOCKER_PLAIN_CONTAINER_ID)
        .expect("plain fixture container")
        .clone();
    assert!(aggregate_docker_containers(&[one_off]).is_empty());
    assert!(aggregate_docker_containers(&[plain]).is_empty());
}

#[test]
fn service_labels_keep_only_otti_prefix_and_lowest_id_replica() {
    let containers = load_fixture_containers();
    let nodes = aggregate_docker_containers(&containers);
    let web = find_service_node(&nodes, TEST_COMPOSE_SERVICE_WEB);
    let web_labels = web.get_labels();
    assert_eq!(
        web_labels,
        BTreeMap::from([(TEST_LABEL_KEY.to_owned(), TEST_LABEL_VALUE.to_owned())])
    );
    assert!(!web_labels.contains_key(TEST_DOCKER_IGNORED_LABEL_KEY));
    assert!(!web_labels.contains_key(COMPOSE_PROJECT_LABEL));
    assert!(!web_labels.contains_key(COMPOSE_SERVICE_LABEL));
    let db = find_service_node(&nodes, TEST_COMPOSE_SERVICE_DB);
    assert_eq!(
        db.get_labels(),
        BTreeMap::from([(
            TEST_DOCKER_DB_ROUTE_HOST_KEY.to_owned(),
            TEST_DOCKER_DB_ROUTE_HOST_VALUE.to_owned(),
        )])
    );
    let worker = find_service_node(&nodes, TEST_COMPOSE_SERVICE_WORKER);
    assert!(worker.get_labels().is_empty());
}

#[test]
fn service_image_metadata_uses_lowest_id_replica() {
    let containers = load_fixture_containers();
    let nodes = aggregate_docker_containers(&containers);
    let web = find_service_node(&nodes, TEST_COMPOSE_SERVICE_WEB);
    let web_image = web
        .get_metadata()
        .get(DOCKER_IMAGE_METADATA_KEY)
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    assert_eq!(web_image.as_deref(), Some(TEST_DOCKER_WEB_IMAGE));
    let db = find_service_node(&nodes, TEST_COMPOSE_SERVICE_DB);
    let db_image = db
        .get_metadata()
        .get(DOCKER_IMAGE_METADATA_KEY)
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    assert_eq!(db_image.as_deref(), Some(TEST_DOCKER_DB_IMAGE));
    let worker = find_service_node(&nodes, TEST_COMPOSE_SERVICE_WORKER);
    let worker_image = worker
        .get_metadata()
        .get(DOCKER_IMAGE_METADATA_KEY)
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    assert_eq!(worker_image.as_deref(), Some(TEST_DOCKER_WORKER_IMAGE));
}

#[test]
fn compose_depends_on_label_parses_sibling_services() {
    assert_eq!(
        parse_compose_depends_on(TEST_DOCKER_WEB_DEPENDS_ON),
        vec![TEST_COMPOSE_SERVICE_DB.to_owned()]
    );
    assert_eq!(
        parse_compose_depends_on(TEST_DOCKER_DEPENDS_ON_MULTI),
        TEST_DOCKER_DEPENDS_ON_SERVICES
            .iter()
            .map(|service| (*service).to_owned())
            .collect::<Vec<String>>()
    );
    assert!(parse_compose_depends_on("").is_empty());
    let containers = load_fixture_containers();
    let nodes = aggregate_docker_containers(&containers);
    let web = find_service_node(&nodes, TEST_COMPOSE_SERVICE_WEB);
    assert_eq!(
        web.get_starts_after(),
        vec![TEST_COMPOSE_SERVICE_DB.to_owned()]
    );
    let db = find_service_node(&nodes, TEST_COMPOSE_SERVICE_DB);
    assert!(db.get_starts_after().is_empty());
}

#[test]
fn compose_depends_on_sorts_and_deduplicates_sibling_services() {
    let expected: Vec<String> = TEST_DOCKER_DEPENDS_ON_SERVICES
        .iter()
        .map(|service| (*service).to_owned())
        .collect();
    assert_eq!(
        parse_compose_depends_on(TEST_DOCKER_DEPENDS_ON_UNSORTED_DUPLICATE),
        expected
    );
    assert_eq!(
        parse_compose_depends_on(TEST_DOCKER_DEPENDS_ON_MULTI),
        expected
    );
}

#[test]
fn docker_collector_uses_injected_fixture_source() {
    let source = FixtureDockerSource {
        containers: load_fixture_containers(),
    };
    let collector = DockerCollector::from_source(Box::new(source));
    let nodes = collector
        .collect_nodes()
        .expect("collect fixture containers");
    let keys: Vec<String> = nodes.iter().map(|node| node.get_key()).collect();
    assert_eq!(keys, build_expected_service_keys());
    let kinds: Vec<&str> = nodes.iter().map(|node| node.get_kind()).collect();
    assert!(
        kinds
            .iter()
            .all(|kind| *kind == otti_api::constant::NODE_KIND_CONTAINER)
    );
}

#[test]
fn docker_collector_reports_unavailable_for_missing_socket() {
    let directory = tempfile::tempdir().expect("temp dir");
    let socket = directory.path().join(MISSING_DOCKER_SOCKET_FILE_NAME);
    let collector = DockerCollector::new(&socket);
    let error = match collector.collect_nodes() {
        Ok(_) => panic!("expected missing Docker socket error"),
        Err(error) => error,
    };
    assert!(matches!(error, CollectError::Unavailable(_)));
}

#[test]
fn collector_builder_includes_native_and_docker_collectors() {
    let directory = tempfile::tempdir().expect("temp dir");
    let mut config = build_test_agent_config(directory.path().to_path_buf());
    config.collectors.push(CollectorConfig::Docker {
        socket: Some(PathBuf::from(TEST_DOCKER_SOCKET_PATH)),
    });
    let collectors = build_collectors(&config);
    assert_eq!(collectors.len(), 2);
    let watchers = build_docker_event_watchers(&config);
    assert_eq!(watchers.len(), 1);
}

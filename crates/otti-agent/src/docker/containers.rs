//! Docker container shapes and Compose service aggregation.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use otti_api::constant::{LABEL_PREFIX, NODE_KIND_CONTAINER};
use otti_api::{CollectError, Collector, Liveness, ObservedNode};
use serde::{Deserialize, Serialize};

use crate::constant::{
    COMPOSE_DEPENDS_ON_ENTRY_SEPARATOR, COMPOSE_DEPENDS_ON_FIELD_SEPARATOR,
    COMPOSE_DEPENDS_ON_LABEL, COMPOSE_ONE_OFF_LABEL, COMPOSE_ONE_OFF_TRUE_VALUE,
    COMPOSE_PROJECT_LABEL, COMPOSE_SERVICE_LABEL, CONTAINER_KEY_PREFIX, CONTAINER_KEY_SEPARATOR,
    DOCKER_CONTAINER_STATE_RUNNING, DOCKER_IMAGE_METADATA_KEY,
};

use super::source::BollardDockerSource;

/// One Docker container as the Docker collector reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DockerContainer {
    /// Container ID used to pick a deterministic replica.
    pub id: String,
    /// Image reference the container runs.
    pub image: String,
    /// Container state as reported by Docker, e.g. `running`.
    pub state: String,
    /// Container labels.
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
}

/// Source of Docker containers read by [`DockerCollector`].
pub trait DockerContainerSource: Send + Sync {
    /// Lists every container, including stopped ones.
    fn list_containers(&self) -> Result<Vec<DockerContainer>, CollectError>;
}

/// Collector that turns a Docker daemon's Compose containers into service
/// nodes.
pub struct DockerCollector {
    source: Box<dyn DockerContainerSource>,
}

impl DockerCollector {
    /// Builds a collector for the Docker daemon listening on `socket`.
    pub fn new(socket: &Path) -> Self {
        Self {
            source: Box::new(BollardDockerSource::new(socket)),
        }
    }

    /// Builds a collector from an injected container source, used by tests and
    /// non-daemon fixtures.
    pub fn from_source(source: Box<dyn DockerContainerSource>) -> Self {
        Self { source }
    }
}

impl Collector for DockerCollector {
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError> {
        let containers = self.source.list_containers()?;
        let nodes = aggregate_docker_containers(&containers);
        Ok(nodes
            .into_iter()
            .map(|node| Box::new(node) as Box<dyn ObservedNode>)
            .collect())
    }
}

/// One Compose service node aggregated from its containers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockerServiceNode {
    /// Compose project name.
    pub project: String,
    /// Compose service name.
    pub service: String,
    /// Image of the service's deterministic replica.
    pub image: String,
    /// Liveness counts across the service's containers.
    pub liveness: Liveness,
    /// `io.otti.*` labels of the service's deterministic replica.
    pub labels: BTreeMap<String, String>,
    /// Sibling services this service starts after.
    pub starts_after: Vec<String>,
}

impl ObservedNode for DockerServiceNode {
    fn get_key(&self) -> String {
        format!(
            "{CONTAINER_KEY_PREFIX}{}{CONTAINER_KEY_SEPARATOR}{}",
            self.project, self.service
        )
    }

    fn get_kind(&self) -> &str {
        NODE_KIND_CONTAINER
    }

    fn get_name(&self) -> &str {
        &self.service
    }

    fn get_liveness(&self) -> Liveness {
        self.liveness
    }

    fn get_labels(&self) -> BTreeMap<String, String> {
        self.labels.clone()
    }

    fn get_group(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn get_metadata(&self) -> BTreeMap<String, serde_json::Value> {
        let mut metadata = BTreeMap::new();
        metadata.insert(
            DOCKER_IMAGE_METADATA_KEY.to_owned(),
            serde_json::Value::String(self.image.clone()),
        );
        metadata
    }

    fn get_starts_after(&self) -> Vec<String> {
        self.starts_after.clone()
    }
}

fn is_one_off_container(container: &DockerContainer) -> bool {
    container
        .labels
        .get(COMPOSE_ONE_OFF_LABEL)
        .map(String::as_str)
        == Some(COMPOSE_ONE_OFF_TRUE_VALUE)
}

fn get_compose_label<'a>(container: &'a DockerContainer, label: &str) -> Option<&'a str> {
    container
        .labels
        .get(label)
        .map(String::as_str)
        .filter(|value| !value.is_empty())
}

fn filter_otti_labels(labels: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    labels
        .iter()
        .filter(|(key, _)| key.starts_with(LABEL_PREFIX))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

/// Groups Compose containers into one node per service, sorted by node key.
///
/// One-off containers are dropped and non-Compose containers are skipped. The
/// image, labels and dependencies of a service come from its lowest-ID
/// container, which makes the result deterministic across daemon responses.
pub fn aggregate_docker_containers(containers: &[DockerContainer]) -> Vec<DockerServiceNode> {
    let mut groups: BTreeMap<(String, String), Vec<&DockerContainer>> = BTreeMap::new();
    for container in containers {
        if is_one_off_container(container) {
            continue;
        }
        let Some(project) = get_compose_label(container, COMPOSE_PROJECT_LABEL) else {
            continue;
        };
        let Some(service) = get_compose_label(container, COMPOSE_SERVICE_LABEL) else {
            continue;
        };
        groups
            .entry((project.to_owned(), service.to_owned()))
            .or_default()
            .push(container);
    }
    let mut nodes = Vec::with_capacity(groups.len());
    for ((project, service), mut replicas) in groups {
        replicas.sort_by(|left, right| left.id.cmp(&right.id));
        let Some(first) = replicas.first().copied() else {
            continue;
        };
        let replicas_count = u32::try_from(replicas.len()).unwrap_or(u32::MAX);
        let running_count = replicas
            .iter()
            .filter(|container| container.state == DOCKER_CONTAINER_STATE_RUNNING)
            .count();
        let running_replicas = u32::try_from(running_count).unwrap_or(u32::MAX);
        let labels = filter_otti_labels(&first.labels);
        let starts_after = first
            .labels
            .get(COMPOSE_DEPENDS_ON_LABEL)
            .map(|value| parse_compose_depends_on(value))
            .unwrap_or_default();
        nodes.push(DockerServiceNode {
            project,
            service,
            image: first.image.clone(),
            liveness: Liveness {
                running: running_replicas > 0,
                replicas: replicas_count,
                running_replicas,
            },
            labels,
            starts_after,
        });
    }
    nodes.sort_by_key(|node| node.get_key());
    nodes
}

/// Parses sorted, deduplicated sibling service names from a Compose
/// `depends_on` label value.
pub fn parse_compose_depends_on(value: &str) -> Vec<String> {
    let services: BTreeSet<String> = value
        .split(COMPOSE_DEPENDS_ON_ENTRY_SEPARATOR)
        .filter_map(|entry| {
            let service = entry
                .split(COMPOSE_DEPENDS_ON_FIELD_SEPARATOR)
                .next()
                .map(str::trim)
                .unwrap_or_default();
            if service.is_empty() {
                None
            } else {
                Some(service.to_owned())
            }
        })
        .collect();
    services.into_iter().collect()
}

//! Docker container collection over the local Unix socket and Compose grouping.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};

use otti_api::{CollectError, Collector, Liveness, ObservedNode};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::agent::RescanTrigger;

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

/// Docker daemon source reached through bollard over the local Unix socket.
///
/// `Collector::collect_nodes` is synchronous while bollard is asynchronous and
/// the agent already runs inside a Tokio runtime, where blocking on another
/// runtime would panic. This source therefore sends each daemon request to a
/// dedicated worker thread that owns its own current-thread Tokio runtime and
/// waits for the reply, so the collector works from any caller thread.
#[allow(dead_code)]
struct BollardDockerSource {
    socket: PathBuf,
    docker: bollard::Docker,
}

impl BollardDockerSource {
    /// Connects to the Docker daemon on `socket` using bollard's Unix transport.
    #[allow(dead_code)]
    fn connect(socket: &Path) -> Result<Self, CollectError> {
        let _ = socket;
        todo!()
    }
}

impl DockerContainerSource for BollardDockerSource {
    fn list_containers(&self) -> Result<Vec<DockerContainer>, CollectError> {
        let _ = self;
        todo!()
    }
}

/// Collector that turns a Docker daemon's Compose containers into service
/// nodes.
#[allow(dead_code)]
pub struct DockerCollector {
    source: Box<dyn DockerContainerSource>,
}

impl DockerCollector {
    /// Builds a collector for the Docker daemon listening on `socket`.
    pub fn new(socket: &Path) -> Self {
        let _ = socket;
        todo!()
    }

    /// Builds a collector from an injected container source, used by tests and
    /// non-daemon fixtures.
    pub fn from_source(source: Box<dyn DockerContainerSource>) -> Self {
        let _ = source;
        todo!()
    }
}

impl Collector for DockerCollector {
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError> {
        let _ = self;
        todo!()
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
        let _ = self;
        todo!()
    }

    fn get_kind(&self) -> &str {
        todo!()
    }

    fn get_name(&self) -> &str {
        let _ = self;
        todo!()
    }

    fn get_liveness(&self) -> Liveness {
        let _ = self;
        todo!()
    }

    fn get_labels(&self) -> BTreeMap<String, String> {
        let _ = self;
        todo!()
    }

    fn get_group(&self) -> Option<&str> {
        let _ = self;
        todo!()
    }

    fn get_starts_after(&self) -> Vec<String> {
        let _ = self;
        todo!()
    }

    fn get_metadata(&self) -> BTreeMap<String, serde_json::Value> {
        let _ = self;
        todo!()
    }
}

/// Groups Compose containers into one node per service, sorted by node key.
///
/// One-off containers are dropped and non-Compose containers are skipped. The
/// image, labels and dependencies of a service come from its lowest-ID
/// container, which makes the result deterministic across daemon responses.
pub fn aggregate_docker_containers(containers: &[DockerContainer]) -> Vec<DockerServiceNode> {
    let _ = containers;
    todo!()
}

/// Parses sibling service names from a Compose `depends_on` label value.
pub fn parse_compose_depends_on(value: &str) -> Vec<String> {
    let _ = value;
    todo!()
}

/// Whether a Docker container event action can change Compose service nodes.
pub fn should_rescan_for_docker_event(action: &str) -> bool {
    let _ = action;
    todo!()
}

/// Watches Docker daemon container events and requests full snapshot resyncs.
///
/// A stream end or error reconnects and triggers a resync because events may
/// have been missed while the stream was down.
#[allow(dead_code)]
pub struct DockerEventWatcher {
    socket: PathBuf,
}

impl DockerEventWatcher {
    /// Builds a watcher for the Docker daemon listening on `socket`.
    pub fn new(socket: &Path) -> Self {
        let _ = socket;
        todo!()
    }

    /// Listens for container events until `shutdown` resolves, sending a
    /// [`RescanTrigger`] for each event that can change Compose services.
    pub async fn run<F>(&mut self, trigger: mpsc::Sender<RescanTrigger>, shutdown: F)
    where
        F: Future<Output = ()> + Send,
    {
        let _ = (self, trigger, shutdown);
        todo!()
    }
}

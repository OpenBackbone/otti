//! Docker container collection over the local Unix socket and Compose grouping.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Mutex;
use std::sync::mpsc::{self as std_mpsc, Receiver, Sender};
use std::time::Duration as StdDuration;

use bollard::models::{ContainerSummary, EventMessage, EventMessageTypeEnum};
use bollard::query_parameters::{
    EventsOptions, EventsOptionsBuilder, ListContainersOptionsBuilder,
};
use futures_util::StreamExt;
use otti_api::constant::{LABEL_PREFIX, NODE_KIND_CONTAINER};
use otti_api::{CollectError, Collector, Liveness, ObservedNode};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::agent::RescanTrigger;
use crate::constant::{
    COLLECTOR_ERROR_LOG_PREFIX, COMPOSE_DEPENDS_ON_ENTRY_SEPARATOR,
    COMPOSE_DEPENDS_ON_FIELD_SEPARATOR, COMPOSE_DEPENDS_ON_LABEL, COMPOSE_ONE_OFF_LABEL,
    COMPOSE_ONE_OFF_TRUE_VALUE, COMPOSE_PROJECT_LABEL, COMPOSE_SERVICE_LABEL, CONTAINER_KEY_PREFIX,
    CONTAINER_KEY_SEPARATOR, DOCKER_CONNECT_ERROR_PREFIX, DOCKER_CONTAINER_STATE_RUNNING,
    DOCKER_EVENT_ACTION_DETAIL_SEPARATOR, DOCKER_EVENT_ERROR_PREFIX, DOCKER_EVENT_FILTER_TYPE_KEY,
    DOCKER_EVENT_RECONNECT_DELAY_SECONDS, DOCKER_EVENT_TYPE_CONTAINER, DOCKER_IMAGE_METADATA_KEY,
    DOCKER_LIST_ERROR_PREFIX, DOCKER_REQUEST_TIMEOUT_SECONDS, DOCKER_RESYNC_EVENT_ACTIONS,
    DOCKER_RUNTIME_START_ERROR_PREFIX, DOCKER_SOCKET_PATH_UTF8_MESSAGE,
    DOCKER_WORKER_START_ERROR_PREFIX, DOCKER_WORKER_STOPPED_MESSAGE, DOCKER_WORKER_THREAD_NAME,
};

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

/// One request sent to the Docker worker thread.
struct DockerListRequest {
    reply: Sender<Result<Vec<DockerContainer>, CollectError>>,
}

/// Docker daemon source reached through bollard over the local Unix socket.
///
/// `Collector::collect_nodes` is synchronous while bollard is asynchronous and
/// the agent already runs inside a Tokio runtime, where blocking on another
/// runtime would panic. This source therefore sends each daemon request to a
/// dedicated worker thread that owns its own current-thread Tokio runtime and
/// waits for the reply, so the collector works from any caller thread.
struct BollardDockerSource {
    requests: Mutex<Result<Sender<DockerListRequest>, String>>,
}

impl BollardDockerSource {
    /// Starts a worker thread that serves container list requests for `socket`.
    fn new(socket: &Path) -> Self {
        let (sender, receiver) = std_mpsc::channel();
        let socket = socket.to_path_buf();
        let thread_name = DOCKER_WORKER_THREAD_NAME.to_owned();
        let spawned = std::thread::Builder::new()
            .name(thread_name)
            .spawn(move || run_docker_worker(socket, receiver));
        let requests = match spawned {
            Ok(_) => Ok(sender),
            Err(error) => Err(format!("{DOCKER_WORKER_START_ERROR_PREFIX}{error}")),
        };
        Self {
            requests: Mutex::new(requests),
        }
    }

    fn get_request_sender(&self) -> Result<Sender<DockerListRequest>, CollectError> {
        let guard = match self.requests.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        match &*guard {
            Ok(sender) => Ok(sender.clone()),
            Err(message) => Err(CollectError::Unavailable(message.clone())),
        }
    }
}

impl DockerContainerSource for BollardDockerSource {
    fn list_containers(&self) -> Result<Vec<DockerContainer>, CollectError> {
        let sender = self.get_request_sender()?;
        let (reply_sender, reply_receiver) = std_mpsc::channel();
        let request = DockerListRequest {
            reply: reply_sender,
        };
        sender
            .send(request)
            .map_err(|_| CollectError::Unavailable(DOCKER_WORKER_STOPPED_MESSAGE.to_owned()))?;
        match reply_receiver.recv() {
            Ok(result) => result,
            Err(_) => Err(CollectError::Unavailable(
                DOCKER_WORKER_STOPPED_MESSAGE.to_owned(),
            )),
        }
    }
}

/// Runs the dedicated worker thread with its own current-thread Tokio runtime.
fn run_docker_worker(socket: PathBuf, receiver: Receiver<DockerListRequest>) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    let runtime = match runtime {
        Ok(runtime) => runtime,
        Err(error) => {
            let message = format!("{DOCKER_RUNTIME_START_ERROR_PREFIX}{error}");
            while let Ok(request) = receiver.recv() {
                let _ = request
                    .reply
                    .send(Err(CollectError::Unavailable(message.clone())));
            }
            return;
        }
    };
    while let Ok(request) = receiver.recv() {
        let result = runtime.block_on(list_bollard_containers(&socket));
        let _ = request.reply.send(result);
    }
}

/// Connects bollard to the local Docker daemon Unix socket at `socket`.
fn connect_bollard_docker(socket: &Path) -> Result<bollard::Docker, CollectError> {
    let socket_text = socket
        .to_str()
        .ok_or_else(|| CollectError::Unavailable(DOCKER_SOCKET_PATH_UTF8_MESSAGE.to_owned()))?;
    bollard::Docker::connect_with_socket(
        socket_text,
        DOCKER_REQUEST_TIMEOUT_SECONDS,
        bollard::API_DEFAULT_VERSION,
    )
    .map_err(|error| CollectError::Unavailable(format!("{DOCKER_CONNECT_ERROR_PREFIX}{error}")))
}

/// Lists all Docker containers, including stopped ones.
async fn list_bollard_containers(socket: &Path) -> Result<Vec<DockerContainer>, CollectError> {
    let docker = connect_bollard_docker(socket)?;
    let options = ListContainersOptionsBuilder::new().all(true).build();
    let summaries = docker
        .list_containers(Some(options))
        .await
        .map_err(|error| CollectError::Unavailable(format!("{DOCKER_LIST_ERROR_PREFIX}{error}")))?;
    Ok(summaries
        .into_iter()
        .map(convert_bollard_container)
        .collect())
}

/// Converts a bollard container summary into the collector's container shape.
fn convert_bollard_container(summary: ContainerSummary) -> DockerContainer {
    let ContainerSummary {
        id,
        image,
        image_id,
        state,
        labels,
        ..
    } = summary;
    let state = state.map(|value| value.to_string()).unwrap_or_default();
    let labels = labels.unwrap_or_default().into_iter().collect();
    let image = image.or(image_id).unwrap_or_default();
    DockerContainer {
        id: id.unwrap_or_default(),
        image,
        state,
        labels,
    }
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

    fn get_starts_after(&self) -> Vec<String> {
        self.starts_after.clone()
    }

    fn get_metadata(&self) -> BTreeMap<String, serde_json::Value> {
        BTreeMap::from([(
            DOCKER_IMAGE_METADATA_KEY.to_owned(),
            serde_json::Value::String(self.image.clone()),
        )])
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

/// Sends a rescan trigger without blocking, returning false when the receiver
/// is closed.
pub fn try_send_rescan_trigger(trigger: &mpsc::Sender<RescanTrigger>) -> bool {
    match trigger.try_send(RescanTrigger) {
        Ok(()) | Err(mpsc::error::TrySendError::Full(_)) => true,
        Err(mpsc::error::TrySendError::Closed(_)) => false,
    }
}

/// Whether a Docker container event action can change Compose service nodes.
pub fn should_rescan_for_docker_event(action: &str) -> bool {
    let action_name = action
        .split(DOCKER_EVENT_ACTION_DETAIL_SEPARATOR)
        .next()
        .map(str::trim)
        .unwrap_or_default();
    DOCKER_RESYNC_EVENT_ACTIONS.contains(&action_name)
}

/// Watches Docker daemon container events and requests full snapshot resyncs.
///
/// A stream end or error reconnects and triggers a resync because events may
/// have been missed while the stream was down.
pub struct DockerEventWatcher {
    socket: PathBuf,
}

impl DockerEventWatcher {
    /// Builds a watcher for the Docker daemon listening on `socket`.
    pub fn new(socket: &Path) -> Self {
        Self {
            socket: socket.to_path_buf(),
        }
    }

    /// Listens for container events until `shutdown` resolves, sending a
    /// [`RescanTrigger`] for each event that can change Compose services.
    pub async fn run<F>(&mut self, trigger: mpsc::Sender<RescanTrigger>, shutdown: F)
    where
        F: Future<Output = ()> + Send,
    {
        let shutdown = shutdown;
        tokio::pin!(shutdown);
        loop {
            let docker = match connect_bollard_docker(&self.socket) {
                Ok(docker) => docker,
                Err(error) => {
                    eprintln!("{COLLECTOR_ERROR_LOG_PREFIX}{error}");
                    if wait_for_reconnect(shutdown.as_mut()).await {
                        return;
                    }
                    continue;
                }
            };
            if !try_send_rescan_trigger(&trigger) {
                return;
            }
            let options = build_events_options();
            let mut events = Box::pin(docker.events(Some(options)));
            loop {
                let should_rescan = tokio::select! {
                    biased;
                    _ = shutdown.as_mut() => return,
                    next = events.next() => {
                        match next {
                            Some(Ok(message)) => is_rescan_event(&message),
                            Some(Err(error)) => {
                                eprintln!("{COLLECTOR_ERROR_LOG_PREFIX}{DOCKER_EVENT_ERROR_PREFIX}{error}");
                                break;
                            }
                            None => break,
                        }
                    }
                };
                if should_rescan && !try_send_rescan_trigger(&trigger) {
                    return;
                }
            }
            if wait_for_reconnect(shutdown.as_mut()).await {
                return;
            }
        }
    }
}

/// Builds the server-side filter for container event messages.
fn build_events_options() -> EventsOptions {
    let filters = HashMap::from([(
        DOCKER_EVENT_FILTER_TYPE_KEY.to_owned(),
        vec![DOCKER_EVENT_TYPE_CONTAINER.to_owned()],
    )]);
    EventsOptionsBuilder::new().filters(&filters).build()
}

/// Whether an event message is a container event that can change services.
fn is_rescan_event(message: &EventMessage) -> bool {
    match message.typ {
        Some(EventMessageTypeEnum::CONTAINER) => message
            .action
            .as_deref()
            .map(should_rescan_for_docker_event)
            .unwrap_or(false),
        _ => false,
    }
}

/// Waits to reconnect, returning true when shutdown wins.
async fn wait_for_reconnect<F>(shutdown: Pin<&mut F>) -> bool
where
    F: Future<Output = ()>,
{
    let delay = StdDuration::from_secs(DOCKER_EVENT_RECONNECT_DELAY_SECONDS);
    tokio::select! {
        biased;
        _ = shutdown => true,
        _ = tokio::time::sleep(delay) => false,
    }
}

//! Docker container collection over the local Unix socket and Compose grouping.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::mpsc::{self as std_mpsc, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration as StdDuration, Instant as StdInstant};

use bollard::ClientVersion;
use bollard::models::{ContainerSummary, EventMessage, EventMessageTypeEnum};
use bollard::query_parameters::{
    EventsOptions, EventsOptionsBuilder, ListContainersOptionsBuilder,
};
use futures_util::StreamExt;
use otti_api::constant::{LABEL_PREFIX, NODE_KIND_CONTAINER};
use otti_api::{CollectError, Collector, Liveness, ObservedNode};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use tokio::sync::mpsc;

use crate::agent::RescanTrigger;
use crate::constant::{
    COLLECTOR_ERROR_LOG_PREFIX, COMPOSE_DEPENDS_ON_ENTRY_SEPARATOR,
    COMPOSE_DEPENDS_ON_FIELD_SEPARATOR, COMPOSE_DEPENDS_ON_LABEL, COMPOSE_ONE_OFF_LABEL,
    COMPOSE_ONE_OFF_TRUE_VALUE, COMPOSE_PROJECT_LABEL, COMPOSE_SERVICE_LABEL, CONTAINER_KEY_PREFIX,
    CONTAINER_KEY_SEPARATOR, DOCKER_CONNECT_ERROR_PREFIX, DOCKER_CONTAINER_STATE_RUNNING,
    DOCKER_EVENT_ACTION_DETAIL_SEPARATOR, DOCKER_EVENT_ERROR_PREFIX,
    DOCKER_EVENT_FAILURE_LOG_INTERVAL_SECONDS, DOCKER_EVENT_FILTER_TYPE_KEY,
    DOCKER_EVENT_RECONNECT_BACKOFF_MULTIPLIER, DOCKER_EVENT_RECONNECT_DELAY_SECONDS,
    DOCKER_EVENT_RECONNECT_MAX_DELAY_SECONDS, DOCKER_EVENT_TYPE_CONTAINER,
    DOCKER_IMAGE_METADATA_KEY, DOCKER_LIST_ERROR_PREFIX, DOCKER_REQUEST_TIMEOUT_SECONDS,
    DOCKER_RESYNC_EVENT_ACTIONS, DOCKER_RUNTIME_START_ERROR_PREFIX,
    DOCKER_SOCKET_PATH_UTF8_MESSAGE, DOCKER_WORKER_START_ERROR_PREFIX,
    DOCKER_WORKER_STOPPED_MESSAGE, DOCKER_WORKER_THREAD_NAME,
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
/// waits for the reply, respawning the worker once if it died.
struct BollardDockerSource {
    spawner: DockerWorkerSpawner,
    slot: Mutex<DockerWorkerSlot>,
}

/// Creates a fresh worker connection for a Docker daemon request loop.
type DockerWorkerSpawner = Arc<dyn Fn() -> Result<DockerWorkerConnection, String> + Send + Sync>;

/// The channel sender and thread handle of one spawned Docker worker.
struct DockerWorkerConnection {
    sender: Sender<DockerListRequest>,
    handle: JoinHandle<()>,
}

/// One live Docker worker identified so concurrent callers respawn it once.
struct DockerWorker {
    id: u64,
    sender: Sender<DockerListRequest>,
    handle: JoinHandle<()>,
}

/// The current Docker worker and the last spawn error of its slot.
struct DockerWorkerSlot {
    worker: Option<DockerWorker>,
    last_error: Option<String>,
    next_id: u64,
}

impl BollardDockerSource {
    /// Starts a worker thread that serves container list requests for `socket`.
    fn new(socket: &Path) -> Self {
        let socket = socket.to_path_buf();
        let spawner: DockerWorkerSpawner =
            Arc::new(move || spawn_docker_worker_connection(&socket));
        Self::with_spawner(spawner)
    }

    fn with_spawner(spawner: DockerWorkerSpawner) -> Self {
        let mut slot = DockerWorkerSlot {
            worker: None,
            last_error: None,
            next_id: 0,
        };
        spawn_docker_worker_into(&mut slot, &spawner);
        Self {
            spawner,
            slot: Mutex::new(slot),
        }
    }

    fn lock_slot(&self) -> MutexGuard<'_, DockerWorkerSlot> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn get_worker(&self) -> Result<(u64, Sender<DockerListRequest>), CollectError> {
        let mut slot = self.lock_slot();
        ensure_docker_worker(&mut slot, &self.spawner);
        match &slot.worker {
            Some(worker) => Ok((worker.id, worker.sender.clone())),
            None => Err(build_worker_unavailable(&slot)),
        }
    }

    fn respawn_worker(
        &self,
        failed_worker_id: u64,
    ) -> Result<(u64, Sender<DockerListRequest>), CollectError> {
        let mut slot = self.lock_slot();
        let is_failed_worker = match &slot.worker {
            Some(worker) => worker.id == failed_worker_id,
            None => false,
        };
        let should_spawn = if is_failed_worker {
            reap_docker_worker(&mut slot);
            true
        } else {
            slot.worker.is_none()
        };
        if should_spawn {
            spawn_docker_worker_into(&mut slot, &self.spawner);
        }
        match &slot.worker {
            Some(worker) => Ok((worker.id, worker.sender.clone())),
            None => Err(build_worker_unavailable(&slot)),
        }
    }

    fn send_worker_request(
        &self,
        worker_id: u64,
        sender: &Sender<DockerListRequest>,
    ) -> Result<Result<Vec<DockerContainer>, CollectError>, ()> {
        let (reply_sender, reply_receiver) = std_mpsc::channel();
        let request = DockerListRequest {
            reply: reply_sender,
        };
        if sender.send(request).is_err() {
            return Err(());
        }
        let reply = reply_receiver.recv();
        let worker_finished = {
            let slot = self.lock_slot();
            match &slot.worker {
                Some(worker) => worker.id == worker_id && worker.handle.is_finished(),
                None => false,
            }
        };
        match reply {
            Ok(result) if !worker_finished => Ok(result),
            Ok(_) | Err(_) => Err(()),
        }
    }
}

impl DockerContainerSource for BollardDockerSource {
    fn list_containers(&self) -> Result<Vec<DockerContainer>, CollectError> {
        let (worker_id, sender) = self.get_worker()?;
        match self.send_worker_request(worker_id, &sender) {
            Ok(result) => result,
            Err(()) => {
                let (next_id, next_sender) = self.respawn_worker(worker_id)?;
                match self.send_worker_request(next_id, &next_sender) {
                    Ok(result) => result,
                    Err(()) => Err(CollectError::Unavailable(
                        DOCKER_WORKER_STOPPED_MESSAGE.to_owned(),
                    )),
                }
            }
        }
    }
}

fn spawn_docker_worker_connection(socket: &Path) -> Result<DockerWorkerConnection, String> {
    let (sender, receiver) = std_mpsc::channel();
    let socket = socket.to_path_buf();
    let thread_name = DOCKER_WORKER_THREAD_NAME.to_owned();
    let spawned = std::thread::Builder::new()
        .name(thread_name)
        .spawn(move || run_docker_worker(socket, receiver));
    match spawned {
        Ok(handle) => Ok(DockerWorkerConnection { sender, handle }),
        Err(error) => Err(format!("{DOCKER_WORKER_START_ERROR_PREFIX}{error}")),
    }
}

fn spawn_docker_worker_into(slot: &mut DockerWorkerSlot, spawner: &DockerWorkerSpawner) {
    match spawner() {
        Ok(connection) => {
            let next_id = slot.next_id.saturating_add(1);
            slot.next_id = next_id;
            slot.worker = Some(DockerWorker {
                id: next_id,
                sender: connection.sender,
                handle: connection.handle,
            });
            slot.last_error = None;
        }
        Err(error) => {
            slot.worker = None;
            slot.last_error = Some(error);
        }
    }
}

fn ensure_docker_worker(slot: &mut DockerWorkerSlot, spawner: &DockerWorkerSpawner) {
    let finished = slot
        .worker
        .as_ref()
        .map(|worker| worker.handle.is_finished())
        .unwrap_or(false);
    if finished {
        reap_docker_worker(slot);
    }
    if slot.worker.is_none() {
        spawn_docker_worker_into(slot, spawner);
    }
}

fn reap_docker_worker(slot: &mut DockerWorkerSlot) {
    let Some(worker) = slot.worker.take() else {
        return;
    };
    drop(worker.sender);
    let _ = worker.handle.join();
}

fn build_worker_unavailable(slot: &DockerWorkerSlot) -> CollectError {
    let message = slot
        .last_error
        .clone()
        .unwrap_or_else(|| DOCKER_WORKER_STOPPED_MESSAGE.to_owned());
    CollectError::Unavailable(message)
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

/// Docker Engine API version used for every bollard request.
///
/// Pinned within the range common daemons accept instead of bollard's default
/// 1.57, which is newer than the Engine 29.1 maximum of 1.52; 1.44 is the
/// Docker 25+ floor and is accepted by the Engine 29.1 range of 1.44 to 1.52.
const DOCKER_API_VERSION: ClientVersion = ClientVersion {
    major_version: 1,
    minor_version: 44,
};

/// Connects bollard to the local Docker daemon Unix socket at `socket`.
fn connect_bollard_docker(socket: &Path) -> Result<bollard::Docker, CollectError> {
    let socket_text = socket
        .to_str()
        .ok_or_else(|| CollectError::Unavailable(DOCKER_SOCKET_PATH_UTF8_MESSAGE.to_owned()))?;
    bollard::Docker::connect_with_socket(
        socket_text,
        DOCKER_REQUEST_TIMEOUT_SECONDS,
        &DOCKER_API_VERSION,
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

/// Whether a Docker event stream attempt failed while connecting or streaming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DockerEventFailureKind {
    Connect,
    Stream,
}

/// Exponential backoff between Docker event stream reconnect attempts.
struct ReconnectBackoff {
    next_delay: StdDuration,
}

impl ReconnectBackoff {
    fn new() -> Self {
        Self {
            next_delay: StdDuration::from_secs(DOCKER_EVENT_RECONNECT_DELAY_SECONDS),
        }
    }

    fn next_delay(&mut self) -> StdDuration {
        let delay = self.next_delay;
        let maximum = StdDuration::from_secs(DOCKER_EVENT_RECONNECT_MAX_DELAY_SECONDS);
        self.next_delay = std::cmp::min(
            delay.saturating_mul(DOCKER_EVENT_RECONNECT_BACKOFF_MULTIPLIER),
            maximum,
        );
        delay
    }

    fn reset(&mut self) {
        self.next_delay = StdDuration::from_secs(DOCKER_EVENT_RECONNECT_DELAY_SECONDS);
    }
}

/// Rate-limits repeated Docker event failure logs to transitions and a slow interval.
struct FailureLogThrottle {
    last_failure: Option<(DockerEventFailureKind, StdInstant)>,
}

impl FailureLogThrottle {
    fn new() -> Self {
        Self { last_failure: None }
    }

    fn reset(&mut self) {
        self.last_failure = None;
    }

    fn should_log(&mut self, kind: DockerEventFailureKind, now: StdInstant) -> bool {
        let should_log = match self.last_failure {
            None => true,
            Some((last_kind, last_at)) => {
                last_kind != kind
                    || now.saturating_duration_since(last_at)
                        >= StdDuration::from_secs(DOCKER_EVENT_FAILURE_LOG_INTERVAL_SECONDS)
            }
        };
        if should_log {
            self.last_failure = Some((kind, now));
        }
        should_log
    }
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
        let mut backoff = ReconnectBackoff::new();
        let mut failure_log = FailureLogThrottle::new();
        loop {
            let docker = match connect_bollard_docker(&self.socket) {
                Ok(docker) => docker,
                Err(error) => {
                    if failure_log.should_log(DockerEventFailureKind::Connect, StdInstant::now()) {
                        eprintln!("{COLLECTOR_ERROR_LOG_PREFIX}{error}");
                    }
                    if wait_for_reconnect(&mut backoff, shutdown.as_mut()).await {
                        return;
                    }
                    continue;
                }
            };
            // Capture the replay start immediately before the rescan trigger so
            // events emitted until the stream subscribes are replayed by Docker.
            let since = get_current_docker_events_since();
            if !try_send_rescan_trigger(&trigger) {
                return;
            }
            let options = build_events_options(&since);
            let mut events = Box::pin(docker.events(Some(options)));
            loop {
                let should_rescan = tokio::select! {
                    biased;
                    _ = shutdown.as_mut() => return,
                    next = events.next() => {
                        match next {
                            Some(Ok(message)) => {
                                // Bollard opens the events stream lazily; the
                                // first message confirms a live connection.
                                backoff.reset();
                                failure_log.reset();
                                is_rescan_event(&message)
                            }
                            Some(Err(error)) => {
                                if failure_log.should_log(DockerEventFailureKind::Stream, StdInstant::now()) {
                                    eprintln!("{COLLECTOR_ERROR_LOG_PREFIX}{DOCKER_EVENT_ERROR_PREFIX}{error}");
                                }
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
            if wait_for_reconnect(&mut backoff, shutdown.as_mut()).await {
                return;
            }
        }
    }
}

/// Returns the current Unix time in whole seconds accepted by Docker's `since`
/// parameter; the experimental daemon rejects RFC3339 timestamps here.
fn get_current_docker_events_since() -> String {
    OffsetDateTime::now_utc().unix_timestamp().to_string()
}

/// Builds the server-side filter and replay start for container event messages.
fn build_events_options(since: &str) -> EventsOptions {
    let filters = HashMap::from([(
        DOCKER_EVENT_FILTER_TYPE_KEY.to_owned(),
        vec![DOCKER_EVENT_TYPE_CONTAINER.to_owned()],
    )]);
    EventsOptionsBuilder::new()
        .filters(&filters)
        .since(since)
        .build()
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
async fn wait_for_reconnect<F>(backoff: &mut ReconnectBackoff, shutdown: Pin<&mut F>) -> bool
where
    F: Future<Output = ()>,
{
    let delay = backoff.next_delay();
    tokio::select! {
        biased;
        _ = shutdown => true,
        _ = tokio::time::sleep(delay) => false,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[test]
    fn pinned_docker_api_version_is_within_daemon_range() {
        assert_eq!(DOCKER_API_VERSION.major_version, 1);
        assert_eq!(DOCKER_API_VERSION.minor_version, 44);
    }

    #[test]
    fn events_options_include_container_filter_and_since() {
        let since = get_current_docker_events_since();
        assert!(!since.is_empty());
        assert!(since.chars().all(|character| character.is_ascii_digit()));
        let options = build_events_options(&since);
        assert_eq!(options.since, Some(since));
        let filters = options.filters.expect("container filter");
        assert_eq!(
            filters.get(DOCKER_EVENT_FILTER_TYPE_KEY),
            Some(&vec![DOCKER_EVENT_TYPE_CONTAINER.to_owned()])
        );
    }

    #[test]
    fn reconnect_backoff_grows_exponentially_and_resets() {
        let base = DOCKER_EVENT_RECONNECT_DELAY_SECONDS;
        let maximum = DOCKER_EVENT_RECONNECT_MAX_DELAY_SECONDS;
        let mut backoff = ReconnectBackoff::new();
        let mut expected = base;
        for _ in 0..8 {
            assert_eq!(backoff.next_delay(), StdDuration::from_secs(expected));
            expected = std::cmp::min(
                expected * u64::from(DOCKER_EVENT_RECONNECT_BACKOFF_MULTIPLIER),
                maximum,
            );
        }
        backoff.reset();
        assert_eq!(backoff.next_delay(), StdDuration::from_secs(base));
    }

    #[test]
    fn failure_log_throttle_logs_first_transition_interval_and_reset() {
        let mut throttle = FailureLogThrottle::new();
        let start = StdInstant::now();
        assert!(throttle.should_log(DockerEventFailureKind::Connect, start));
        assert!(!throttle.should_log(
            DockerEventFailureKind::Connect,
            start + StdDuration::from_secs(1)
        ));
        assert!(throttle.should_log(
            DockerEventFailureKind::Stream,
            start + StdDuration::from_secs(1)
        ));
        assert!(!throttle.should_log(
            DockerEventFailureKind::Stream,
            start + StdDuration::from_secs(2)
        ));
        assert!(throttle.should_log(
            DockerEventFailureKind::Stream,
            start
                + StdDuration::from_secs(1)
                + StdDuration::from_secs(DOCKER_EVENT_FAILURE_LOG_INTERVAL_SECONDS)
        ));
        throttle.reset();
        assert!(throttle.should_log(DockerEventFailureKind::Connect, start));
    }

    #[test]
    fn docker_worker_respawns_and_retries_after_panic() {
        let spawn_count = Arc::new(AtomicUsize::new(0));
        let request_count = Arc::new(AtomicUsize::new(0));
        let spawner: DockerWorkerSpawner = {
            let spawn_count = Arc::clone(&spawn_count);
            let request_count = Arc::clone(&request_count);
            Arc::new(move || {
                spawn_count.fetch_add(1, Ordering::SeqCst);
                let (sender, receiver) = std_mpsc::channel::<DockerListRequest>();
                let request_count = Arc::clone(&request_count);
                let handle = std::thread::spawn(move || {
                    while let Ok(request) = receiver.recv() {
                        let call = request_count.fetch_add(1, Ordering::SeqCst);
                        if call == 0 {
                            panic!("synthetic Docker worker panic");
                        }
                        let _ = request.reply.send(Ok(Vec::new()));
                    }
                });
                Ok(DockerWorkerConnection { sender, handle })
            })
        };
        let source = BollardDockerSource::with_spawner(spawner);
        let containers = source
            .list_containers()
            .expect("retry after respawn succeeds");
        assert!(containers.is_empty());
        assert_eq!(spawn_count.load(Ordering::SeqCst), 2);
        assert_eq!(request_count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn docker_worker_respawns_again_after_a_later_death() {
        let spawn_count = Arc::new(AtomicUsize::new(0));
        let request_count = Arc::new(AtomicUsize::new(0));
        let spawner: DockerWorkerSpawner = {
            let spawn_count = Arc::clone(&spawn_count);
            let request_count = Arc::clone(&request_count);
            Arc::new(move || {
                spawn_count.fetch_add(1, Ordering::SeqCst);
                let (sender, receiver) = std_mpsc::channel::<DockerListRequest>();
                let request_count = Arc::clone(&request_count);
                let handle = std::thread::spawn(move || {
                    while let Ok(request) = receiver.recv() {
                        let call = request_count.fetch_add(1, Ordering::SeqCst);
                        if call == 0 || call == 2 {
                            panic!("synthetic Docker worker panic");
                        }
                        let _ = request.reply.send(Ok(Vec::new()));
                    }
                });
                Ok(DockerWorkerConnection { sender, handle })
            })
        };
        let source = BollardDockerSource::with_spawner(spawner);
        assert!(source.list_containers().expect("first request").is_empty());
        assert!(source.list_containers().expect("second request").is_empty());
        assert_eq!(spawn_count.load(Ordering::SeqCst), 3);
        assert_eq!(request_count.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn docker_worker_spawn_failure_returns_unavailable() {
        let spawn_count = Arc::new(AtomicUsize::new(0));
        let spawner: DockerWorkerSpawner = {
            let spawn_count = Arc::clone(&spawn_count);
            Arc::new(move || {
                let attempt = spawn_count.fetch_add(1, Ordering::SeqCst);
                if attempt > 0 {
                    return Err(DOCKER_WORKER_STOPPED_MESSAGE.to_owned());
                }
                let (sender, receiver) = std_mpsc::channel::<DockerListRequest>();
                let handle = std::thread::spawn(move || {
                    if let Ok(_request) = receiver.recv() {
                        panic!("synthetic Docker worker panic");
                    }
                });
                Ok(DockerWorkerConnection { sender, handle })
            })
        };
        let source = BollardDockerSource::with_spawner(spawner);
        let error = match source.list_containers() {
            Ok(_) => panic!("expected unavailable worker error"),
            Err(error) => error,
        };
        assert!(
            matches!(error, CollectError::Unavailable(message) if message == DOCKER_WORKER_STOPPED_MESSAGE)
        );
        assert_eq!(spawn_count.load(Ordering::SeqCst), 2);
    }
}

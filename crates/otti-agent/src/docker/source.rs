//! Bollard-backed Docker container source with its dedicated worker thread.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self as std_mpsc, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use bollard::models::ContainerSummary;
use bollard::query_parameters::ListContainersOptionsBuilder;
use otti_api::CollectError;

use crate::constant::{
    DOCKER_API_VERSION, DOCKER_CONNECT_ERROR_PREFIX, DOCKER_LIST_ERROR_PREFIX,
    DOCKER_REQUEST_TIMEOUT_SECONDS, DOCKER_RUNTIME_START_ERROR_PREFIX,
    DOCKER_SOCKET_PATH_UTF8_MESSAGE, DOCKER_WORKER_START_ERROR_PREFIX,
    DOCKER_WORKER_STOPPED_MESSAGE, DOCKER_WORKER_THREAD_NAME,
};

use super::containers::{DockerContainer, DockerContainerSource};

/// One request sent to the Docker worker thread.
pub struct DockerListRequest {
    /// Channel the worker answers the container list on.
    pub reply: Sender<Result<Vec<DockerContainer>, CollectError>>,
}

/// Docker daemon source reached through bollard over the local Unix socket.
///
/// `Collector::collect_nodes` is synchronous while bollard is asynchronous and
/// the agent already runs inside a Tokio runtime, where blocking on another
/// runtime would panic. This source therefore sends each daemon request to a
/// dedicated worker thread that owns its own current-thread Tokio runtime and
/// waits for the reply, respawning the worker once if it died.
pub struct BollardDockerSource {
    spawner: DockerWorkerSpawner,
    slot: Mutex<DockerWorkerSlot>,
}

/// Creates a fresh worker connection for a Docker daemon request loop.
pub type DockerWorkerSpawner =
    Arc<dyn Fn() -> Result<DockerWorkerConnection, String> + Send + Sync>;

/// The channel sender and thread handle of one spawned Docker worker.
pub struct DockerWorkerConnection {
    /// Channel that delivers requests to the worker.
    pub sender: Sender<DockerListRequest>,
    /// Thread the worker runs on.
    pub handle: JoinHandle<()>,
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

fn get_worker_endpoint(
    slot: &DockerWorkerSlot,
) -> Result<(u64, Sender<DockerListRequest>), CollectError> {
    match &slot.worker {
        Some(worker) => Ok((worker.id, worker.sender.clone())),
        None => Err(build_worker_unavailable(slot)),
    }
}

impl BollardDockerSource {
    /// Starts a worker thread that serves container list requests for `socket`.
    pub(super) fn new(socket: &Path) -> Self {
        let socket = socket.to_path_buf();
        let spawner: DockerWorkerSpawner =
            Arc::new(move || spawn_docker_worker_connection(&socket));
        Self::with_spawner(spawner)
    }

    /// Builds a source whose workers come from `spawner`, so callers choose how
    /// each worker connects and serves requests.
    pub fn with_spawner(spawner: DockerWorkerSpawner) -> Self {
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
        get_worker_endpoint(&slot)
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
        if is_failed_worker {
            reap_docker_worker(&mut slot);
        }
        if slot.worker.is_none() {
            spawn_docker_worker_into(&mut slot, &self.spawner);
        }
        get_worker_endpoint(&slot)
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

/// Connects bollard to the local Docker daemon Unix socket at `socket`.
pub(super) fn connect_bollard_docker(socket: &Path) -> Result<bollard::Docker, CollectError> {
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

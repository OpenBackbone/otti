//! The Docker source respawns a dead worker once per request and reports the
//! worker unavailable when it can't respawn.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

use common::constant::{
    TEST_DOCKER_WORKER_FIRST_FAILING_SPAWN, TEST_DOCKER_WORKER_PANIC_MESSAGE,
    TEST_DOCKER_WORKER_PANIC_ON_FIRST_AND_THIRD_REQUESTS,
    TEST_DOCKER_WORKER_PANIC_ON_FIRST_REQUEST,
};
use otti_agent::constant::DOCKER_WORKER_STOPPED_MESSAGE;
use otti_agent::docker::{
    BollardDockerSource, DockerContainerSource, DockerListRequest, DockerWorkerConnection,
    DockerWorkerSpawner,
};
use otti_api::CollectError;

/// How many workers a fake spawner started and how many requests they took.
#[derive(Default)]
struct WorkerCounts {
    spawns: AtomicUsize,
    requests: AtomicUsize,
}

impl WorkerCounts {
    fn get_spawns(&self) -> usize {
        self.spawns.load(Ordering::SeqCst)
    }

    fn get_requests(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }
}

/// Builds a spawner of fake workers that panic on the request numbers in
/// `panicking_requests` and fail to spawn from `first_failing_spawn` on.
fn build_fake_spawner(
    counts: &Arc<WorkerCounts>,
    panicking_requests: &'static [usize],
    first_failing_spawn: Option<usize>,
) -> DockerWorkerSpawner {
    let counts = Arc::clone(counts);
    Arc::new(move || {
        let spawn = counts.spawns.fetch_add(1, Ordering::SeqCst);
        if first_failing_spawn.is_some_and(|first| spawn >= first) {
            return Err(DOCKER_WORKER_STOPPED_MESSAGE.to_owned());
        }
        let (sender, receiver) = mpsc::channel::<DockerListRequest>();
        let counts = Arc::clone(&counts);
        let handle = std::thread::spawn(move || {
            while let Ok(request) = receiver.recv() {
                let call = counts.requests.fetch_add(1, Ordering::SeqCst);
                if panicking_requests.contains(&call) {
                    panic!("{TEST_DOCKER_WORKER_PANIC_MESSAGE}");
                }
                let _ = request.reply.send(Ok(Vec::new()));
            }
        });
        Ok(DockerWorkerConnection { sender, handle })
    })
}

#[test]
fn docker_worker_respawns_and_retries_after_panic() {
    let counts = Arc::new(WorkerCounts::default());
    let source = BollardDockerSource::with_spawner(build_fake_spawner(
        &counts,
        &TEST_DOCKER_WORKER_PANIC_ON_FIRST_REQUEST,
        None,
    ));
    let containers = source
        .list_containers()
        .expect("retry after respawn succeeds");
    assert!(containers.is_empty());
    assert_eq!(counts.get_spawns(), 2);
    assert_eq!(counts.get_requests(), 2);
}

#[test]
fn docker_worker_respawns_again_after_a_later_death() {
    let counts = Arc::new(WorkerCounts::default());
    let source = BollardDockerSource::with_spawner(build_fake_spawner(
        &counts,
        &TEST_DOCKER_WORKER_PANIC_ON_FIRST_AND_THIRD_REQUESTS,
        None,
    ));
    assert!(source.list_containers().expect("first request").is_empty());
    assert!(source.list_containers().expect("second request").is_empty());
    assert_eq!(counts.get_spawns(), 3);
    assert_eq!(counts.get_requests(), 4);
}

#[test]
fn docker_worker_spawn_failure_returns_unavailable() {
    let counts = Arc::new(WorkerCounts::default());
    let source = BollardDockerSource::with_spawner(build_fake_spawner(
        &counts,
        &TEST_DOCKER_WORKER_PANIC_ON_FIRST_REQUEST,
        Some(TEST_DOCKER_WORKER_FIRST_FAILING_SPAWN),
    ));
    let error = match source.list_containers() {
        Ok(_) => panic!("expected unavailable worker error"),
        Err(error) => error,
    };
    assert!(
        matches!(error, CollectError::Unavailable(message) if message == DOCKER_WORKER_STOPPED_MESSAGE)
    );
    assert_eq!(counts.get_spawns(), 2);
}

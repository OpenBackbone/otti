//! Docker event filtering for rescan triggers.

mod common;

use std::time::Duration;

use common::constant::*;
use otti_agent::docker::{DockerEventWatcher, should_rescan_for_docker_event};
use tokio::sync::{mpsc, oneshot};

#[test]
fn container_lifecycle_events_request_rescan() {
    for action in TEST_DOCKER_RESYNC_ACTIONS {
        assert!(should_rescan_for_docker_event(action), "action: {action}");
    }
}

#[test]
fn unrelated_container_event_does_not_request_rescan() {
    assert!(!should_rescan_for_docker_event(
        TEST_DOCKER_NON_RESYNC_ACTION
    ));
}

#[tokio::test]
async fn docker_event_watcher_stops_on_shutdown_without_daemon() {
    let directory = tempfile::tempdir().expect("temp dir");
    let socket = directory.path().join(MISSING_DOCKER_SOCKET_FILE_NAME);
    let mut watcher = DockerEventWatcher::new(&socket);
    let (trigger_sender, trigger_receiver) = mpsc::channel(1);
    let (shutdown_sender, shutdown_receiver) = oneshot::channel::<()>();
    let handle = tokio::spawn(async move {
        watcher
            .run(trigger_sender, async move {
                let _ = shutdown_receiver.await;
            })
            .await;
    });
    shutdown_sender.send(()).expect("send shutdown");
    let timeout = Duration::from_millis(DOCKER_WATCHER_SHUTDOWN_TIMEOUT_MILLISECONDS);
    tokio::time::timeout(timeout, handle)
        .await
        .expect("watcher stopped before timeout")
        .expect("watcher task");
    drop(trigger_receiver);
}

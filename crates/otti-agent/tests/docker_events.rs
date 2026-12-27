//! Docker event filtering for rescan triggers, reconnect backoff and failure
//! log throttling.

mod common;

use std::time::{Duration, Instant};

use common::constant::*;
use otti_agent::agent::RescanTrigger;
use otti_agent::constant::{
    DOCKER_EVENT_FAILURE_LOG_INTERVAL_SECONDS, DOCKER_EVENT_RECONNECT_BACKOFF_MULTIPLIER,
    DOCKER_EVENT_RECONNECT_DELAY_SECONDS, DOCKER_EVENT_RECONNECT_MAX_DELAY_SECONDS,
    RESCAN_CHANNEL_CAPACITY,
};
use otti_agent::docker::{
    DockerEventFailureKind, DockerEventWatcher, FailureLogThrottle, ReconnectBackoff,
    should_rescan_for_docker_event, try_send_rescan_trigger,
};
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

#[test]
fn rescan_trigger_coalesces_when_channel_is_full_and_stops_when_closed() {
    let (sender, mut receiver) = mpsc::channel(RESCAN_CHANNEL_CAPACITY);
    for _ in 0..RESCAN_CHANNEL_CAPACITY {
        sender
            .try_send(RescanTrigger)
            .expect("channel has capacity");
    }
    assert!(try_send_rescan_trigger(&sender));
    let mut received = 0;
    while receiver.try_recv().is_ok() {
        received += 1;
    }
    assert_eq!(received, RESCAN_CHANNEL_CAPACITY);
    drop(receiver);
    assert!(!try_send_rescan_trigger(&sender));
}

#[test]
fn reconnect_backoff_grows_exponentially_and_resets() {
    let base = DOCKER_EVENT_RECONNECT_DELAY_SECONDS;
    let maximum = DOCKER_EVENT_RECONNECT_MAX_DELAY_SECONDS;
    let mut backoff = ReconnectBackoff::new();
    let mut expected = base;
    for _ in 0..8 {
        assert_eq!(backoff.next_delay(), Duration::from_secs(expected));
        expected = std::cmp::min(
            expected * u64::from(DOCKER_EVENT_RECONNECT_BACKOFF_MULTIPLIER),
            maximum,
        );
    }
    backoff.reset();
    assert_eq!(backoff.next_delay(), Duration::from_secs(base));
}

#[test]
fn failure_log_throttle_logs_first_transition_interval_and_reset() {
    let mut throttle = FailureLogThrottle::new();
    let start = Instant::now();
    assert!(throttle.should_log(DockerEventFailureKind::Connect, start));
    assert!(!throttle.should_log(
        DockerEventFailureKind::Connect,
        start + Duration::from_secs(1)
    ));
    assert!(throttle.should_log(
        DockerEventFailureKind::Stream,
        start + Duration::from_secs(1)
    ));
    assert!(!throttle.should_log(
        DockerEventFailureKind::Stream,
        start + Duration::from_secs(2)
    ));
    assert!(throttle.should_log(
        DockerEventFailureKind::Stream,
        start
            + Duration::from_secs(1)
            + Duration::from_secs(DOCKER_EVENT_FAILURE_LOG_INTERVAL_SECONDS)
    ));
    throttle.reset();
    assert!(throttle.should_log(DockerEventFailureKind::Connect, start));
}

//! Docker event filtering for rescan triggers.

mod common;

use common::constant::*;
use otti_agent::docker::should_rescan_for_docker_event;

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

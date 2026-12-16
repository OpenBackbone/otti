//! Agent loop: snapshots, heartbeats, leaving and fatal errors.

mod common;

use common::build_test_agent_config;
use common::build_test_self_node;
use common::constant::*;
use common::fake_api::{FakeAgentApi, RecordedCall};
use otti_agent::AgentError;
use otti_agent::agent::AgentLoop;
use otti_agent::api::ApiError;
use otti_agent::constant::AGENT_CONFIG_FORMAT;
use otti_agent::snapshot::SnapshotBuilder;
use otti_agent::state::AgentState;
use otti_api::constant::PROBLEM_CODE_UNAUTHORIZED;
use otti_api::{HeartbeatReply, Problem};
use tokio::sync::oneshot;

fn build_state(directory: &tempfile::TempDir) -> AgentState {
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    AgentState::open(&state_dir).expect("open state")
}

fn build_snapshot_builder() -> SnapshotBuilder {
    SnapshotBuilder::new(Box::new(build_test_self_node()), false, Vec::new())
}

fn build_unauthorized_problem() -> Problem {
    serde_json::from_str(PROBLEM_UNAUTHORIZED_JSON).expect("unauthorized problem fixture")
}

#[tokio::test]
async fn first_message_is_full_report() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let config = build_test_agent_config(state.get_state_directory().to_path_buf());
    let api = FakeAgentApi::new();
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    api.trigger_shutdown_after_calls(1, shutdown_sender);
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        build_snapshot_builder(),
        TEST_COLLECT_TOKEN.to_owned(),
    );
    agent_loop
        .run(async move {
            let _ = shutdown_receiver.await;
        })
        .await
        .expect("agent loop");
    let calls = api.get_calls();
    match &calls[0] {
        RecordedCall::Report(report) => {
            assert_eq!(report.format, AGENT_CONFIG_FORMAT);
            assert_eq!(report.sequence, 1);
            assert!(report.ttl_seconds.is_none());
            assert_eq!(report.subject.name, TEST_AGENT_NAME);
        }
        other => panic!("expected report, got {other:?}"),
    }
}

#[tokio::test]
async fn heartbeat_uses_increasing_sequence() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let config = build_test_agent_config(state.get_state_directory().to_path_buf());
    let api = FakeAgentApi::new();
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    api.trigger_shutdown_after_calls(2, shutdown_sender);
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        build_snapshot_builder(),
        TEST_COLLECT_TOKEN.to_owned(),
    );
    agent_loop
        .run(async move {
            let _ = shutdown_receiver.await;
        })
        .await
        .expect("agent loop");
    let calls = api.get_calls();
    match (&calls[0], &calls[1]) {
        (RecordedCall::Report(report), RecordedCall::Heartbeat(heartbeat)) => {
            assert_eq!(report.sequence, 1);
            assert_eq!(heartbeat.sequence, 2);
            assert_eq!(
                heartbeat.snapshot_hash,
                otti_api::compute_snapshot_hash(report)
            );
        }
        other => panic!("expected report then heartbeat, got {other:?}"),
    }
}

#[tokio::test]
async fn want_snapshot_triggers_immediate_full_report() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let config = build_test_agent_config(state.get_state_directory().to_path_buf());
    let api = FakeAgentApi::new();
    let reply: HeartbeatReply =
        serde_json::from_str(HEARTBEAT_REPLY_WANT_SNAPSHOT_JSON).expect("reply fixture");
    api.push_heartbeat_reply(Ok(reply));
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    api.trigger_shutdown_after_calls(3, shutdown_sender);
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        build_snapshot_builder(),
        TEST_COLLECT_TOKEN.to_owned(),
    );
    agent_loop
        .run(async move {
            let _ = shutdown_receiver.await;
        })
        .await
        .expect("agent loop");
    let calls = api.get_calls();
    match &calls[2] {
        RecordedCall::Report(report) => {
            assert_eq!(report.sequence, 3);
        }
        other => panic!("expected report after want_snapshot, got {other:?}"),
    }
}

#[tokio::test]
async fn snapshot_interval_sends_full_report() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let mut config = build_test_agent_config(state.get_state_directory().to_path_buf());
    config.heartbeat_interval_seconds = TEST_SNAPSHOT_INTERVAL_SECONDS;
    config.snapshot_interval_seconds = 1;
    let api = FakeAgentApi::new();
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    api.trigger_shutdown_after_calls(2, shutdown_sender);
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        build_snapshot_builder(),
        TEST_COLLECT_TOKEN.to_owned(),
    );
    agent_loop
        .run(async move {
            let _ = shutdown_receiver.await;
        })
        .await
        .expect("agent loop");
    let calls = api.get_calls();
    match (&calls[0], &calls[1]) {
        (RecordedCall::Report(first), RecordedCall::Report(second)) => {
            assert_eq!(first.sequence, 1);
            assert_eq!(second.sequence, 2);
        }
        other => panic!("expected two reports, got {other:?}"),
    }
}

#[tokio::test]
async fn shutdown_sends_leaving_with_current_instance() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let config = build_test_agent_config(state.get_state_directory().to_path_buf());
    let api = FakeAgentApi::new();
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    api.trigger_shutdown_after_calls(2, shutdown_sender);
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        build_snapshot_builder(),
        TEST_COLLECT_TOKEN.to_owned(),
    );
    agent_loop
        .run(async move {
            let _ = shutdown_receiver.await;
        })
        .await
        .expect("agent loop");
    let calls = api.get_calls();
    let report_instance_id = match &calls[0] {
        RecordedCall::Report(report) => report.instance_id,
        other => panic!("expected report first, got {other:?}"),
    };
    match calls.last() {
        Some(RecordedCall::Leaving(leaving)) => {
            assert_eq!(leaving.instance_id, report_instance_id);
        }
        other => panic!("expected leaving last, got {other:?}"),
    }
}

#[tokio::test]
async fn auth_rejection_is_fatal() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let mut config = build_test_agent_config(state.get_state_directory().to_path_buf());
    config.snapshot_interval_seconds = TEST_SNAPSHOT_INTERVAL_SECONDS;
    let api = FakeAgentApi::new();
    api.push_heartbeat_reply(Err(ApiError::Auth(Box::new(build_unauthorized_problem()))));
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        build_snapshot_builder(),
        TEST_COLLECT_TOKEN.to_owned(),
    );
    let result = agent_loop.run(std::future::pending::<()>()).await;
    match result {
        Err(AgentError::Api(ApiError::Auth(problem))) => {
            assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
        }
        other => panic!("expected fatal auth error, got {other:?}"),
    }
}

#[tokio::test]
async fn rejected_report_is_logged_and_loop_continues() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let mut config = build_test_agent_config(state.get_state_directory().to_path_buf());
    config.snapshot_interval_seconds = TEST_SNAPSHOT_INTERVAL_SECONDS;
    let api = FakeAgentApi::new();
    let problem: Problem =
        serde_json::from_str(PROBLEM_BAD_REQUEST_JSON).expect("bad request problem fixture");
    api.push_report_result(Err(ApiError::Rejected(Box::new(problem))));
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    api.trigger_shutdown_after_calls(2, shutdown_sender);
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        build_snapshot_builder(),
        TEST_COLLECT_TOKEN.to_owned(),
    );
    agent_loop
        .run(async move {
            let _ = shutdown_receiver.await;
        })
        .await
        .expect("agent loop");
    let calls = api.get_calls();
    assert!(matches!(calls[0], RecordedCall::Report(_)));
    assert!(matches!(calls[1], RecordedCall::Heartbeat(_)));
    assert!(matches!(calls.last(), Some(RecordedCall::Leaving(_))));
}

#[tokio::test]
async fn transient_error_is_retried_at_heartbeat_cadence() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let mut config = build_test_agent_config(state.get_state_directory().to_path_buf());
    config.snapshot_interval_seconds = TEST_SNAPSHOT_INTERVAL_SECONDS;
    let api = FakeAgentApi::new();
    api.push_heartbeat_reply(Err(ApiError::Transient(
        SYNTHETIC_OUTAGE_MESSAGE.to_owned(),
    )));
    api.push_heartbeat_reply(Ok(HeartbeatReply {
        want_snapshot: false,
    }));
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    api.trigger_shutdown_after_calls(3, shutdown_sender);
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        build_snapshot_builder(),
        TEST_COLLECT_TOKEN.to_owned(),
    );
    agent_loop
        .run(async move {
            let _ = shutdown_receiver.await;
        })
        .await
        .expect("agent loop");
    let heartbeat_calls = api
        .get_calls()
        .into_iter()
        .filter(|call| matches!(call, RecordedCall::Heartbeat(_)))
        .count();
    assert!(heartbeat_calls >= 2);
}

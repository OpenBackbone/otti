//! Agent loop: snapshots, heartbeats, leaving and fatal errors.

mod common;

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration as StdDuration;

use common::constant::*;
use common::fake_api::{FakeAgentApi, RecordedCall};
use common::{CallGate, build_test_agent_config, build_test_self_node};
use otti_agent::AgentError;
use otti_agent::agent::{AgentLoop, RescanTrigger};
use otti_agent::api::ApiError;
use otti_agent::config::AgentConfig;
use otti_agent::constant::AGENT_CONFIG_FORMAT;
use otti_agent::native_service::NativeServiceNode;
use otti_agent::snapshot::SnapshotBuilder;
use otti_agent::state::AgentState;
use otti_api::constant::PROBLEM_CODE_UNAUTHORIZED;
use otti_api::{CollectError, Collector, HeartbeatReply, ObservedNode, Problem};
use otti_test_support::constant::{PROBLEM_UNAUTHORIZED_JSON, STATE_DIRECTORY_NAME};
use tokio::sync::{mpsc, oneshot};

struct BlockingCollector {
    gate: Arc<CallGate>,
    calls: AtomicUsize,
}

impl BlockingCollector {
    fn new(gate: Arc<CallGate>) -> Self {
        Self {
            gate,
            calls: AtomicUsize::new(0),
        }
    }
}

impl Collector for BlockingCollector {
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        if call > 0 {
            self.gate.wait_until_released();
        }
        let node = NativeServiceNode {
            name: TEST_NATIVE_SERVICE_NAME.to_owned(),
            labels: BTreeMap::new(),
            metadata: BTreeMap::new(),
        };
        Ok(vec![Box::new(node)])
    }
}

struct CollectorCompletion {
    finished: Mutex<bool>,
    condvar: Condvar,
}

impl CollectorCompletion {
    fn new() -> Self {
        Self {
            finished: Mutex::new(false),
            condvar: Condvar::new(),
        }
    }

    fn mark_finished(&self) {
        let mut finished = self.finished.lock().expect("completion lock");
        *finished = true;
        self.condvar.notify_all();
    }

    fn wait_until_finished(&self) {
        let mut finished = self.finished.lock().expect("completion lock");
        while !*finished {
            finished = self.condvar.wait(finished).expect("completion wait");
        }
    }
}

struct ChangedBlockingCollector {
    gate: Arc<CallGate>,
    completion: Arc<CollectorCompletion>,
    calls: AtomicUsize,
}

impl ChangedBlockingCollector {
    fn new(gate: Arc<CallGate>, completion: Arc<CollectorCompletion>) -> Self {
        Self {
            gate,
            completion,
            calls: AtomicUsize::new(0),
        }
    }
}

impl Collector for ChangedBlockingCollector {
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        let label_value = match call {
            0 => TEST_RESCAN_INITIAL_LABEL_VALUE,
            _ => {
                self.gate.wait_until_released();
                self.completion.mark_finished();
                TEST_RESCAN_CHANGED_LABEL_VALUE
            }
        };
        let labels = BTreeMap::from([(TEST_LABEL_KEY.to_owned(), label_value.to_owned())]);
        let node = NativeServiceNode {
            name: TEST_NATIVE_SERVICE_NAME.to_owned(),
            labels,
            metadata: BTreeMap::new(),
        };
        Ok(vec![Box::new(node)])
    }
}

async fn wait_for_recorded_leaving(api: &FakeAgentApi) {
    loop {
        if api
            .get_calls()
            .iter()
            .any(|call| matches!(call, RecordedCall::Leaving(_)))
        {
            return;
        }
        tokio::task::yield_now().await;
    }
}

async fn wait_for_recorded_call_count(api: &FakeAgentApi, expected: usize) {
    loop {
        if api.get_calls().len() >= expected {
            return;
        }
        tokio::task::yield_now().await;
    }
}

async fn wait_for_recorded_heartbeat(api: &FakeAgentApi) {
    loop {
        if api
            .get_calls()
            .iter()
            .any(|call| matches!(call, RecordedCall::Heartbeat(_)))
        {
            return;
        }
        tokio::task::yield_now().await;
    }
}

fn build_state(directory: &tempfile::TempDir) -> AgentState {
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    AgentState::open(&state_dir).expect("open state")
}

fn build_snapshot_builder() -> SnapshotBuilder {
    SnapshotBuilder::new(Box::new(build_test_self_node()), false, Vec::new())
}

fn build_blocked_collector_config(state: &AgentState) -> AgentConfig {
    AgentConfig {
        heartbeat_interval_seconds: TEST_SHORT_HEARTBEAT_INTERVAL_SECONDS,
        snapshot_interval_seconds: TEST_SNAPSHOT_INTERVAL_SECONDS,
        ..build_test_agent_config(state.get_state_directory().to_path_buf())
    }
}

fn build_agent_loop_for_test(
    config: AgentConfig,
    api: FakeAgentApi,
    state: AgentState,
    snapshot_builder: SnapshotBuilder,
) -> AgentLoop<FakeAgentApi> {
    AgentLoop::new(
        config,
        api,
        state,
        snapshot_builder,
        TEST_COLLECT_TOKEN.to_owned(),
    )
}

async fn join_until_shutdown(
    agent_loop: &mut AgentLoop<FakeAgentApi>,
    shutdown_receiver: oneshot::Receiver<()>,
    controller: impl Future<Output = ()>,
    timeout: StdDuration,
) -> Result<(Result<(), AgentError>, ()), tokio::time::error::Elapsed> {
    tokio::time::timeout(timeout, async {
        tokio::join!(
            agent_loop.run(async move {
                let _ = shutdown_receiver.await;
            }),
            controller,
        )
    })
    .await
}

struct GateReleaseGuard(Arc<CallGate>);

impl Drop for GateReleaseGuard {
    fn drop(&mut self) {
        self.0.release();
    }
}

async fn wait_for_gate(gate: Arc<CallGate>, message: &str) {
    tokio::task::spawn_blocking(move || gate.wait_until_entered())
        .await
        .expect(message);
}

async fn wait_for_blocked_collector_trigger(
    api: &FakeAgentApi,
    gate: &Arc<CallGate>,
    rescan_sender: mpsc::Sender<RescanTrigger>,
) {
    wait_for_recorded_call_count(api, 1).await;
    rescan_sender
        .send(RescanTrigger)
        .await
        .expect("send rescan trigger");
    wait_for_gate(Arc::clone(gate), "wait for blocked collector").await;
}

async fn join_releasing_gate(
    agent_loop: &mut AgentLoop<FakeAgentApi>,
    shutdown_receiver: oneshot::Receiver<()>,
    controller: impl Future<Output = ()>,
    gate: &CallGate,
) -> Result<Result<(), AgentError>, tokio::time::error::Elapsed> {
    let joined = join_until_shutdown(
        agent_loop,
        shutdown_receiver,
        controller,
        StdDuration::from_millis(AGENT_LOOP_TIMEOUT_MILLISECONDS),
    )
    .await;
    gate.release();
    joined.map(|(run_result, ())| run_result)
}

async fn run_blocked_rescan_loop(
    agent_loop: &mut AgentLoop<FakeAgentApi>,
    shutdown_receiver: oneshot::Receiver<()>,
    controller: impl Future<Output = ()>,
    gate: &CallGate,
) -> Result<(), AgentError> {
    join_releasing_gate(agent_loop, shutdown_receiver, controller, gate)
        .await
        .unwrap_or_else(|_| panic!("agent loop timed out while the rescan collector was blocked"))
}

async fn drive_heartbeat_shutdown(
    api: FakeAgentApi,
    gate: Arc<CallGate>,
    shutdown_sender: oneshot::Sender<()>,
) {
    wait_for_recorded_call_count(&api, 1).await;
    wait_for_gate(Arc::clone(&gate), "wait for stalled heartbeat").await;
    let _ = shutdown_sender.send(());
    tokio::time::sleep(StdDuration::from_millis(
        TEST_LATE_TASK_OBSERVATION_MILLISECONDS,
    ))
    .await;
    let leaving_recorded = api
        .get_calls()
        .iter()
        .any(|call| matches!(call, RecordedCall::Leaving(_)));
    gate.release();
    assert!(
        !leaving_recorded,
        "leaving must wait for the in-flight heartbeat"
    );
}

fn get_call_index(
    calls: &[RecordedCall],
    matches_call: impl Fn(&RecordedCall) -> bool,
    missing_message: &str,
) -> usize {
    calls.iter().position(matches_call).expect(missing_message)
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

#[tokio::test]
async fn shutdown_waits_for_in_flight_heartbeat_before_leaving() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let mut config = build_test_agent_config(state.get_state_directory().to_path_buf());
    config.heartbeat_interval_seconds = TEST_SHORT_HEARTBEAT_INTERVAL_SECONDS;
    config.snapshot_interval_seconds = TEST_SNAPSHOT_INTERVAL_SECONDS;
    let api = FakeAgentApi::new();
    let gate = Arc::new(CallGate::new());
    let _gate_guard = GateReleaseGuard(Arc::clone(&gate));
    api.set_heartbeat_gate(Arc::clone(&gate));
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    let mut agent_loop =
        build_agent_loop_for_test(config, api.clone(), state, build_snapshot_builder());
    let controller = drive_heartbeat_shutdown(api.clone(), Arc::clone(&gate), shutdown_sender);
    let joined = join_releasing_gate(&mut agent_loop, shutdown_receiver, controller, &gate).await;
    let run_result = joined.expect("shutdown waited for heartbeat");
    run_result.expect("agent loop");
    let calls = api.get_calls();
    let heartbeat_index = get_call_index(
        &calls,
        |call| matches!(call, RecordedCall::Heartbeat(_)),
        "heartbeat recorded",
    );
    let leaving_index = get_call_index(
        &calls,
        |call| matches!(call, RecordedCall::Leaving(_)),
        "leaving recorded",
    );
    assert!(heartbeat_index < leaving_index);
    assert_eq!(leaving_index, calls.len() - 1);
}

#[tokio::test]
async fn shutdown_during_stalled_report_returns_promptly_and_sends_leaving() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let config = build_test_agent_config(state.get_state_directory().to_path_buf());
    let api = FakeAgentApi::new();
    let gate = Arc::new(CallGate::new());
    let _gate_guard = GateReleaseGuard(Arc::clone(&gate));
    api.set_report_gate(Arc::clone(&gate));
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        build_snapshot_builder(),
        TEST_COLLECT_TOKEN.to_owned(),
    );
    let gate_wait = Arc::clone(&gate);
    let shutdown_driver = async move {
        wait_for_gate(gate_wait, "wait for stalled report").await;
        let _ = shutdown_sender.send(());
    };
    let timeout = StdDuration::from_millis(AGENT_LOOP_PROMPT_TIMEOUT_MILLISECONDS);
    let joined =
        join_until_shutdown(&mut agent_loop, shutdown_receiver, shutdown_driver, timeout).await;
    let calls_while_report_blocked = api.get_calls();
    gate.release();
    let (run_result, ()) = joined.expect("shutdown returned promptly while report put was blocked");
    run_result.expect("agent loop");
    assert_eq!(calls_while_report_blocked.len(), 1);
    assert!(matches!(
        calls_while_report_blocked[0],
        RecordedCall::Leaving(_)
    ));
}

#[tokio::test]
async fn heartbeat_is_sent_while_snapshot_collector_is_blocked() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let config = build_blocked_collector_config(&state);
    let api = FakeAgentApi::new();
    let gate = Arc::new(CallGate::new());
    let _gate_guard = GateReleaseGuard(Arc::clone(&gate));
    let snapshot_builder = SnapshotBuilder::new(
        Box::new(build_test_self_node()),
        false,
        vec![Box::new(BlockingCollector::new(Arc::clone(&gate)))],
    );
    let (rescan_sender, rescan_receiver) = mpsc::channel(1);
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        snapshot_builder,
        TEST_COLLECT_TOKEN.to_owned(),
    )
    .with_rescan_receiver(rescan_receiver);
    let controller_api = api.clone();
    let controller_gate = Arc::clone(&gate);
    let controller = async move {
        wait_for_blocked_collector_trigger(&controller_api, &controller_gate, rescan_sender).await;
        wait_for_recorded_heartbeat(&controller_api).await;
        let calls = controller_api.get_calls();
        let report_count = calls
            .iter()
            .filter(|call| matches!(call, RecordedCall::Report(_)))
            .count();
        assert_eq!(report_count, 1);
        controller_gate.release();
        let _ = shutdown_sender.send(());
    };
    run_blocked_rescan_loop(&mut agent_loop, shutdown_receiver, controller, &gate)
        .await
        .expect("agent loop");
    let calls = api.get_calls();
    assert!(
        calls
            .iter()
            .any(|call| matches!(call, RecordedCall::Heartbeat(_)))
    );
    assert!(matches!(calls.last(), Some(RecordedCall::Leaving(_))));
}

#[tokio::test]
async fn shutdown_cancels_blocked_snapshot_before_late_send() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let api = FakeAgentApi::new();
    let gate = Arc::new(CallGate::new());
    let _gate_guard = GateReleaseGuard(Arc::clone(&gate));
    let completion = Arc::new(CollectorCompletion::new());
    let config = build_blocked_collector_config(&state);
    let snapshot_builder = SnapshotBuilder::new(
        Box::new(build_test_self_node()),
        false,
        vec![Box::new(ChangedBlockingCollector::new(
            Arc::clone(&gate),
            Arc::clone(&completion),
        ))],
    );
    let (rescan_sender, rescan_receiver) = mpsc::channel(1);
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        snapshot_builder,
        TEST_COLLECT_TOKEN.to_owned(),
    )
    .with_rescan_receiver(rescan_receiver);
    let controller_api = api.clone();
    let controller_gate = Arc::clone(&gate);
    let controller_completion = Arc::clone(&completion);
    let controller = async move {
        wait_for_blocked_collector_trigger(&controller_api, &controller_gate, rescan_sender).await;
        let _ = shutdown_sender.send(());
        wait_for_recorded_leaving(&controller_api).await;
        controller_gate.release();
        tokio::task::spawn_blocking(move || {
            controller_completion.wait_until_finished();
        })
        .await
        .expect("wait for collector call to finish");
    };
    run_blocked_rescan_loop(&mut agent_loop, shutdown_receiver, controller, &gate)
        .await
        .expect("agent loop");
    tokio::time::sleep(StdDuration::from_millis(
        TEST_LATE_TASK_OBSERVATION_MILLISECONDS,
    ))
    .await;
    let calls = api.get_calls();
    let leaving_index = calls
        .iter()
        .position(|call| matches!(call, RecordedCall::Leaving(_)))
        .expect("leaving recorded");
    assert_eq!(
        leaving_index,
        calls.len() - 1,
        "late blocked snapshot recorded a call after leaving: {calls:?}"
    );
}

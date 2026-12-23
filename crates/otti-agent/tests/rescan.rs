//! Agent loop rescan trigger behavior for event-driven snapshots.

mod common;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::build_test_agent_config;
use common::build_test_self_node;
use common::constant::*;
use common::fake_api::{FakeAgentApi, RecordedCall};
use otti_agent::agent::{AgentLoop, RescanTrigger};
use otti_agent::native_service::NativeServiceNode;
use otti_agent::snapshot::SnapshotBuilder;
use otti_agent::state::AgentState;
use otti_api::{CollectError, Collector, ObservedNode};
use otti_test_support::constant::STATE_DIRECTORY_NAME;
use tokio::sync::{mpsc, oneshot};

struct ScriptedCollector {
    calls: Arc<AtomicUsize>,
    changes_after_first_call: bool,
}

impl ScriptedCollector {
    fn new(changes_after_first_call: bool) -> (Self, Arc<AtomicUsize>) {
        let calls = Arc::new(AtomicUsize::new(0));
        (
            Self {
                calls: Arc::clone(&calls),
                changes_after_first_call,
            },
            calls,
        )
    }
}

impl Collector for ScriptedCollector {
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        let label_value = if self.changes_after_first_call && call > 0 {
            TEST_RESCAN_CHANGED_LABEL_VALUE
        } else {
            TEST_RESCAN_INITIAL_LABEL_VALUE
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

fn build_state(directory: &tempfile::TempDir) -> AgentState {
    let state_dir = directory.path().join(STATE_DIRECTORY_NAME);
    AgentState::open(&state_dir).expect("open state")
}

fn build_snapshot_builder(changes_after_first_call: bool) -> (SnapshotBuilder, Arc<AtomicUsize>) {
    let (collector, calls) = ScriptedCollector::new(changes_after_first_call);
    (
        SnapshotBuilder::new(
            Box::new(build_test_self_node()),
            false,
            vec![Box::new(collector)],
        ),
        calls,
    )
}

fn spawn_rescan_after_first_call(
    api: FakeAgentApi,
    sender: mpsc::Sender<RescanTrigger>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        while api.get_calls().is_empty() {
            tokio::task::yield_now().await;
        }
        sender
            .send(RescanTrigger)
            .await
            .expect("send rescan trigger");
    })
}

#[tokio::test]
async fn rescan_with_changed_snapshot_sends_report() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let mut config = build_test_agent_config(state.get_state_directory().to_path_buf());
    config.heartbeat_interval_seconds = TEST_SNAPSHOT_INTERVAL_SECONDS;
    config.snapshot_interval_seconds = TEST_SNAPSHOT_INTERVAL_SECONDS;
    let api = FakeAgentApi::new();
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    api.trigger_shutdown_after_calls(2, shutdown_sender);
    let (rescan_sender, rescan_receiver) = mpsc::channel(1);
    let trigger_task = spawn_rescan_after_first_call(api.clone(), rescan_sender);
    let (snapshot_builder, collector_calls) = build_snapshot_builder(true);
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        snapshot_builder,
        TEST_COLLECT_TOKEN.to_owned(),
    )
    .with_rescan_receiver(rescan_receiver);
    agent_loop
        .run(async move {
            let _ = shutdown_receiver.await;
        })
        .await
        .expect("agent loop");
    trigger_task.await.expect("rescan trigger task");
    assert_eq!(collector_calls.load(Ordering::SeqCst), 2);
    let calls = api.get_calls();
    assert_eq!(calls.len(), 3);
    match (&calls[0], &calls[1], &calls[2]) {
        (
            RecordedCall::Report(first),
            RecordedCall::Report(second),
            RecordedCall::Leaving(leaving),
        ) => {
            assert_eq!(first.sequence, 1);
            assert_eq!(second.sequence, 2);
            assert_ne!(
                otti_api::compute_snapshot_hash(first),
                otti_api::compute_snapshot_hash(second)
            );
            assert_eq!(leaving.instance_id, first.instance_id);
        }
        other => panic!("expected two reports then leaving, got {other:?}"),
    }
}

#[tokio::test]
async fn rescan_with_unchanged_snapshot_sends_no_report() {
    let directory = tempfile::tempdir().expect("temp dir");
    let state = build_state(&directory);
    let mut config = build_test_agent_config(state.get_state_directory().to_path_buf());
    config.heartbeat_interval_seconds = 1;
    config.snapshot_interval_seconds = TEST_SNAPSHOT_INTERVAL_SECONDS;
    let api = FakeAgentApi::new();
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    api.trigger_shutdown_after_calls(2, shutdown_sender);
    let (rescan_sender, rescan_receiver) = mpsc::channel(1);
    let trigger_task = spawn_rescan_after_first_call(api.clone(), rescan_sender);
    let (snapshot_builder, collector_calls) = build_snapshot_builder(false);
    let mut agent_loop = AgentLoop::new(
        config,
        api.clone(),
        state,
        snapshot_builder,
        TEST_COLLECT_TOKEN.to_owned(),
    )
    .with_rescan_receiver(rescan_receiver);
    agent_loop
        .run(async move {
            let _ = shutdown_receiver.await;
        })
        .await
        .expect("agent loop");
    trigger_task.await.expect("rescan trigger task");
    assert_eq!(collector_calls.load(Ordering::SeqCst), 2);
    let calls = api.get_calls();
    assert_eq!(calls.len(), 3);
    let report_count = calls
        .iter()
        .filter(|call| matches!(call, RecordedCall::Report(_)))
        .count();
    assert_eq!(report_count, 1);
    let report_instance_id = match &calls[0] {
        RecordedCall::Report(report) => report.instance_id,
        other => panic!("expected report first, got {other:?}"),
    };
    match &calls[1] {
        RecordedCall::Heartbeat(_) => {}
        other => panic!("expected heartbeat after unchanged rescan, got {other:?}"),
    }
    match &calls[2] {
        RecordedCall::Leaving(leaving) => {
            assert_eq!(leaving.instance_id, report_instance_id);
        }
        other => panic!("expected leaving last, got {other:?}"),
    }
}

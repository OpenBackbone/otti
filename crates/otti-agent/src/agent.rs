//! The agent snapshot, heartbeat and leaving loop.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration as StdDuration;

use otti_api::{Heartbeat, HeartbeatReply, Leaving, Timestamp, compute_snapshot_hash};
use time::{Duration, OffsetDateTime};
use tokio::sync::{mpsc, oneshot, watch};
use uuid::Uuid;

use crate::api::{AgentApi, AgentApiClient, ApiError};
use crate::collectors::{build_collectors, build_docker_event_watchers};
use crate::config::AgentConfig;
use crate::constant::{
    AGENT_BACKGROUND_TASK_STOPPED_MESSAGE, API_ERROR_LOG_PREFIX, API_REJECTED_LOG_PREFIX,
    HEARTBEAT_JITTER_PERCENT, PERCENT_MAX, RESCAN_CHANNEL_CAPACITY,
};
use crate::error::AgentError;
use crate::identity::resolve_agent_identity;
use crate::self_node::SelfNode;
use crate::snapshot::SnapshotBuilder;
use crate::state::{AgentState, ensure_collect_token};

/// Signal from an event watcher asking the agent loop to rebuild its snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RescanTrigger;

/// Runs one agent process against the configured server.
///
/// Builds the configured collectors and Docker event watchers, then runs the
/// agent loop until shutdown.
pub async fn run_agent(config: AgentConfig) -> Result<(), AgentError> {
    let state = AgentState::open(&config.state_dir)?;
    let identity = resolve_agent_identity(&config.state_dir)?;
    let api = AgentApiClient::new(config.server_url.clone())?;
    let collect_token = ensure_collect_token(
        &state,
        &identity.reporter_id,
        config.join_token.as_deref(),
        &api,
    )?;
    let subject = SelfNode::from_config(&config, &identity);
    let snapshot_builder = SnapshotBuilder::new(
        Box::new(subject),
        identity.identity_weak,
        build_collectors(&config),
    );
    let (rescan_sender, rescan_receiver) = mpsc::channel(RESCAN_CHANNEL_CAPACITY);
    let (cancellation_sender, cancellation_receiver) = watch::channel(false);
    let shutdown = build_shutdown_signal()?;
    let mut watcher_handles = Vec::new();
    for mut watcher in build_docker_event_watchers(&config) {
        let trigger = rescan_sender.clone();
        let watcher_shutdown = wait_for_cancellation(cancellation_receiver.clone());
        watcher_handles.push(tokio::spawn(async move {
            watcher.run(trigger, watcher_shutdown).await;
        }));
    }
    drop(rescan_sender);
    let mut agent_loop = AgentLoop::new(config, api, state, snapshot_builder, collect_token)
        .with_rescan_receiver(rescan_receiver);
    let result = agent_loop.run(shutdown).await;
    let _ = cancellation_sender.send(true);
    for handle in watcher_handles {
        let _ = handle.await;
    }
    result
}

/// Resolves when the agent cancels its event watcher tasks.
async fn wait_for_cancellation(mut receiver: watch::Receiver<bool>) {
    while receiver.changed().await.is_ok() {
        if *receiver.borrow() {
            return;
        }
    }
}

/// Builds a heartbeat delay from `interval` with ±20% random jitter.
pub fn build_jittered_heartbeat_delay(interval: Duration) -> Duration {
    let span = u32::from(HEARTBEAT_JITTER_PERCENT) * 2 + 1;
    let sample_range = u32::from(u16::MAX) + 1;
    let limit = sample_range - (sample_range % span);
    let mut bytes = [0_u8; 2];
    let offset = loop {
        if getrandom::fill(&mut bytes).is_err() {
            return interval;
        }
        let sample = u32::from(u16::from_le_bytes(bytes));
        if sample < limit {
            break sample % span;
        }
    };
    let percent = u32::from(PERCENT_MAX - HEARTBEAT_JITTER_PERCENT) + offset;
    Duration::nanoseconds_i128(
        interval.whole_nanoseconds() * i128::from(percent) / i128::from(PERCENT_MAX),
    )
}

/// The running agent loop with injectable API client and shutdown future.
pub struct AgentLoop<A> {
    config: AgentConfig,
    api: Arc<A>,
    _state: AgentState,
    snapshot_builder: Arc<Mutex<SnapshotBuilder>>,
    collect_token: String,
    rescan_receiver: Option<mpsc::Receiver<RescanTrigger>>,
    cancelled: Arc<AtomicBool>,
}

/// Sequence and current snapshot hash shared between blocking agent tasks.
struct SharedAgentState {
    sequence: u64,
    snapshot_hash: String,
}

/// Whether a snapshot task always reports or only reports when its hash changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SnapshotReason {
    Full,
    Rescan,
}

/// One event selected by the agent loop's timer and result select.
enum AgentEvent {
    Shutdown,
    SnapshotFinished(Result<Result<(), AgentError>, oneshot::error::RecvError>),
    HeartbeatFinished(
        Result<Result<Option<HeartbeatReply>, AgentError>, oneshot::error::RecvError>,
    ),
    Rescan(Option<RescanTrigger>),
    HeartbeatDue,
    SnapshotDue,
}

/// How a snapshot request proceeds while another snapshot task may be active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SnapshotAction {
    Launch,
    PendFull,
    PendRescan,
}

/// Whether the initial snapshot phase reported or stopped for shutdown.
enum InitialSnapshotOutcome {
    Reported,
    Shutdown,
}

/// Mutable scheduling, in-flight task and coalescing state of the agent loop.
struct AgentLoopState {
    shared_state: Arc<Mutex<SharedAgentState>>,
    snapshot_in_flight: Option<oneshot::Receiver<Result<(), AgentError>>>,
    heartbeat_in_flight: Option<oneshot::Receiver<Result<Option<HeartbeatReply>, AgentError>>>,
    heartbeat_deadline: tokio::time::Instant,
    snapshot_deadline: tokio::time::Instant,
    snapshot_duration: StdDuration,
    base_heartbeat: Duration,
    pending_rescan: bool,
    pending_full_snapshot: bool,
}

impl AgentLoopState {
    fn new(config: &AgentConfig, shared_state: Arc<Mutex<SharedAgentState>>) -> Self {
        let base_heartbeat = Duration::seconds(i64::from(config.heartbeat_interval_seconds));
        let snapshot_duration = StdDuration::from_secs(u64::from(config.snapshot_interval_seconds));
        // Clamp the first heartbeat so an equal snapshot interval cannot run before it.
        let first_heartbeat = std::cmp::min(
            build_jittered_heartbeat_delay(base_heartbeat),
            base_heartbeat,
        );
        let start = tokio::time::Instant::now();
        Self {
            shared_state,
            snapshot_in_flight: None,
            heartbeat_in_flight: None,
            heartbeat_deadline: start + convert_to_std_duration(first_heartbeat),
            snapshot_deadline: start + snapshot_duration,
            snapshot_duration,
            base_heartbeat,
            pending_rescan: false,
            pending_full_snapshot: false,
        }
    }

    async fn receive_event<F>(
        &mut self,
        shutdown: Pin<&mut F>,
        rescan_receiver: &mut Option<mpsc::Receiver<RescanTrigger>>,
    ) -> AgentEvent
    where
        F: Future<Output = ()>,
    {
        let mut shutdown = shutdown;
        tokio::select! {
            biased;
            _ = shutdown.as_mut() => AgentEvent::Shutdown,
            result = receive_oneshot(&mut self.snapshot_in_flight), if self.snapshot_in_flight.is_some() => {
                AgentEvent::SnapshotFinished(result)
            }
            result = receive_oneshot(&mut self.heartbeat_in_flight), if self.heartbeat_in_flight.is_some() => {
                AgentEvent::HeartbeatFinished(result)
            }
            rescan = receive_rescan(rescan_receiver), if rescan_receiver.is_some() => {
                AgentEvent::Rescan(rescan)
            }
            _ = tokio::time::sleep_until(self.heartbeat_deadline), if self.heartbeat_in_flight.is_none() => {
                AgentEvent::HeartbeatDue
            }
            _ = tokio::time::sleep_until(self.snapshot_deadline), if self.heartbeat_in_flight.is_none() => {
                AgentEvent::SnapshotDue
            }
        }
    }

    fn take_pending_snapshot_reason(&mut self) -> Option<SnapshotReason> {
        if self.pending_full_snapshot {
            self.pending_full_snapshot = false;
            self.pending_rescan = false;
            return Some(SnapshotReason::Full);
        }
        if self.pending_rescan {
            self.pending_rescan = false;
            return Some(SnapshotReason::Rescan);
        }
        None
    }

    /// Waits for an in-flight heartbeat so leaving cannot overtake it.
    async fn await_heartbeat_in_flight(&mut self) {
        let Some(receiver) = self.heartbeat_in_flight.take() else {
            return;
        };
        let _ = receiver.await;
    }
}

/// Decides how a snapshot request proceeds while another snapshot may be active.
fn decide_snapshot_action(reason: SnapshotReason, snapshot_busy: bool) -> SnapshotAction {
    match (reason, snapshot_busy) {
        (SnapshotReason::Full, false) => SnapshotAction::Launch,
        (SnapshotReason::Full, true) => SnapshotAction::PendFull,
        (SnapshotReason::Rescan, false) => SnapshotAction::Launch,
        (SnapshotReason::Rescan, true) => SnapshotAction::PendRescan,
    }
}

impl<A: AgentApi + 'static> AgentLoop<A> {
    /// Builds an agent loop from its prepared configuration, state and
    /// snapshot builder.
    pub fn new(
        config: AgentConfig,
        api: A,
        state: AgentState,
        snapshot_builder: SnapshotBuilder,
        collect_token: String,
    ) -> Self {
        Self {
            config,
            api: Arc::new(api),
            _state: state,
            snapshot_builder: Arc::new(Mutex::new(snapshot_builder)),
            collect_token,
            rescan_receiver: None,
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Sets the receiver for rescan triggers sent by event watchers.
    pub fn with_rescan_receiver(mut self, receiver: mpsc::Receiver<RescanTrigger>) -> Self {
        self.rescan_receiver = Some(receiver);
        self
    }

    /// Runs snapshots, heartbeats and leaving until `shutdown` resolves,
    /// returning an error on fatal failures such as rejected authentication.
    pub async fn run<F>(&mut self, shutdown: F) -> Result<(), AgentError>
    where
        F: Future<Output = ()> + Send,
    {
        let instance_id = Uuid::new_v4();
        let shared_state = Arc::new(Mutex::new(SharedAgentState {
            sequence: 0,
            snapshot_hash: String::new(),
        }));
        tokio::pin!(shutdown);
        match self
            .run_initial_snapshot(instance_id, Arc::clone(&shared_state), shutdown.as_mut())
            .await?
        {
            InitialSnapshotOutcome::Reported => {}
            InitialSnapshotOutcome::Shutdown => return Ok(()),
        }
        let mut state = AgentLoopState::new(&self.config, shared_state);
        self.run_event_loop(instance_id, &mut state, shutdown.as_mut())
            .await
    }

    async fn run_initial_snapshot<F>(
        &self,
        instance_id: Uuid,
        shared_state: Arc<Mutex<SharedAgentState>>,
        mut shutdown: Pin<&mut F>,
    ) -> Result<InitialSnapshotOutcome, AgentError>
    where
        F: Future<Output = ()>,
    {
        let mut initial_receiver =
            self.spawn_snapshot(instance_id, shared_state, SnapshotReason::Full);
        let initial_result = tokio::select! {
            biased;
            _ = shutdown.as_mut() => {
                self.cancel_blocking_tasks();
                self.send_leaving_best_effort(instance_id).await;
                return Ok(InitialSnapshotOutcome::Shutdown);
            }
            result = &mut initial_receiver => result,
        };
        handle_snapshot_task_result(initial_result)?;
        Ok(InitialSnapshotOutcome::Reported)
    }

    async fn run_event_loop<F>(
        &mut self,
        instance_id: Uuid,
        state: &mut AgentLoopState,
        mut shutdown: Pin<&mut F>,
    ) -> Result<(), AgentError>
    where
        F: Future<Output = ()> + Send,
    {
        loop {
            let event = state
                .receive_event(shutdown.as_mut(), &mut self.rescan_receiver)
                .await;
            match event {
                AgentEvent::Shutdown => {
                    self.cancel_blocking_tasks();
                    state.await_heartbeat_in_flight().await;
                    self.send_leaving_best_effort(instance_id).await;
                    return Ok(());
                }
                AgentEvent::SnapshotFinished(result) => {
                    self.handle_snapshot_finished(instance_id, state, result)?;
                }
                AgentEvent::HeartbeatFinished(result) => {
                    self.handle_heartbeat_finished(instance_id, state, result)?;
                }
                AgentEvent::Rescan(rescan) => {
                    self.handle_rescan(instance_id, state, rescan);
                }
                AgentEvent::HeartbeatDue => {
                    self.start_heartbeat(instance_id, state);
                }
                AgentEvent::SnapshotDue => {
                    self.handle_snapshot_due(instance_id, state);
                }
            }
        }
    }

    fn handle_snapshot_finished(
        &self,
        instance_id: Uuid,
        state: &mut AgentLoopState,
        result: Result<Result<(), AgentError>, oneshot::error::RecvError>,
    ) -> Result<(), AgentError> {
        state.snapshot_in_flight = None;
        handle_snapshot_task_result(result)?;
        if let Some(reason) = state.take_pending_snapshot_reason() {
            self.start_snapshot(instance_id, state, reason);
        }
        Ok(())
    }

    fn handle_heartbeat_finished(
        &self,
        instance_id: Uuid,
        state: &mut AgentLoopState,
        result: Result<Result<Option<HeartbeatReply>, AgentError>, oneshot::error::RecvError>,
    ) -> Result<(), AgentError> {
        state.heartbeat_in_flight = None;
        let reply = handle_heartbeat_task_result(result)?;
        let now = tokio::time::Instant::now();
        state.heartbeat_deadline =
            now + convert_to_std_duration(build_jittered_heartbeat_delay(state.base_heartbeat));
        if let Some(HeartbeatReply {
            want_snapshot: true,
        }) = reply
        {
            self.request_snapshot(instance_id, state, SnapshotReason::Full);
            state.snapshot_deadline = now + state.snapshot_duration;
        }
        Ok(())
    }

    fn handle_rescan(
        &self,
        instance_id: Uuid,
        state: &mut AgentLoopState,
        rescan: Option<RescanTrigger>,
    ) {
        if rescan.is_none() {
            return;
        }
        self.request_snapshot(instance_id, state, SnapshotReason::Rescan);
    }

    fn handle_snapshot_due(&self, instance_id: Uuid, state: &mut AgentLoopState) {
        let now = tokio::time::Instant::now();
        state.snapshot_deadline = now + state.snapshot_duration;
        self.request_snapshot(instance_id, state, SnapshotReason::Full);
    }

    fn start_heartbeat(&self, instance_id: Uuid, state: &mut AgentLoopState) {
        state.heartbeat_in_flight = Some(spawn_heartbeat_task(
            Arc::clone(&self.api),
            Arc::clone(&state.shared_state),
            self.collect_token.clone(),
            instance_id,
            Arc::clone(&self.cancelled),
        ));
    }

    fn request_snapshot(
        &self,
        instance_id: Uuid,
        state: &mut AgentLoopState,
        reason: SnapshotReason,
    ) {
        match decide_snapshot_action(reason, state.snapshot_in_flight.is_some()) {
            SnapshotAction::Launch => self.start_snapshot(instance_id, state, reason),
            SnapshotAction::PendFull => state.pending_full_snapshot = true,
            SnapshotAction::PendRescan => state.pending_rescan = true,
        }
    }

    fn start_snapshot(
        &self,
        instance_id: Uuid,
        state: &mut AgentLoopState,
        reason: SnapshotReason,
    ) {
        let receiver = self.spawn_snapshot(instance_id, Arc::clone(&state.shared_state), reason);
        state.snapshot_in_flight = Some(receiver);
    }

    fn spawn_snapshot(
        &self,
        instance_id: Uuid,
        shared_state: Arc<Mutex<SharedAgentState>>,
        reason: SnapshotReason,
    ) -> oneshot::Receiver<Result<(), AgentError>> {
        spawn_snapshot_task(
            Arc::clone(&self.api),
            Arc::clone(&self.snapshot_builder),
            shared_state,
            self.collect_token.clone(),
            instance_id,
            reason,
            Arc::clone(&self.cancelled),
        )
    }

    fn cancel_blocking_tasks(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    async fn send_leaving_best_effort(&self, instance_id: Uuid) {
        let api = Arc::clone(&self.api);
        let collect_token = self.collect_token.clone();
        let result = tokio::task::spawn_blocking(move || {
            let leaving = Leaving { instance_id };
            api.send_leaving(&collect_token, &leaving)
        })
        .await;
        match result {
            Ok(Ok(())) => {}
            Ok(Err(error)) => eprintln!("{API_ERROR_LOG_PREFIX}{error}"),
            Err(_) => eprintln!("{API_ERROR_LOG_PREFIX}{AGENT_BACKGROUND_TASK_STOPPED_MESSAGE}"),
        }
    }
}

fn spawn_snapshot_task<A: AgentApi + 'static>(
    api: Arc<A>,
    snapshot_builder: Arc<Mutex<SnapshotBuilder>>,
    shared_state: Arc<Mutex<SharedAgentState>>,
    collect_token: String,
    instance_id: Uuid,
    reason: SnapshotReason,
    cancelled: Arc<AtomicBool>,
) -> oneshot::Receiver<Result<(), AgentError>> {
    let (result_sender, result_receiver) = oneshot::channel();
    // Dropping the handle detaches a stalled build or send on shutdown.
    drop(tokio::task::spawn_blocking(move || {
        let result = run_snapshot_task(
            api,
            snapshot_builder,
            shared_state,
            collect_token,
            instance_id,
            reason,
            cancelled,
        );
        let _ = result_sender.send(result);
    }));
    result_receiver
}

fn run_snapshot_task<A: AgentApi>(
    api: Arc<A>,
    snapshot_builder: Arc<Mutex<SnapshotBuilder>>,
    shared_state: Arc<Mutex<SharedAgentState>>,
    collect_token: String,
    instance_id: Uuid,
    reason: SnapshotReason,
    cancelled: Arc<AtomicBool>,
) -> Result<(), AgentError> {
    let mut report = {
        let mut builder = lock_mutex(&snapshot_builder);
        builder.build_report(instance_id, 0, Timestamp(OffsetDateTime::now_utc()))
    };
    if cancelled.load(Ordering::SeqCst) {
        return Ok(());
    }
    let snapshot_hash = compute_snapshot_hash(&report);
    let sequence = {
        let mut state = lock_mutex(&shared_state);
        if reason == SnapshotReason::Rescan
            && snapshot_hash.as_str() == state.snapshot_hash.as_str()
        {
            return Ok(());
        }
        state.sequence += 1;
        state.snapshot_hash = snapshot_hash;
        state.sequence
    };
    report.sequence = sequence;
    report.sent_at = Timestamp(OffsetDateTime::now_utc());
    match api.put_report(&collect_token, &report) {
        Ok(()) => Ok(()),
        Err(error) => handle_api_error(error),
    }
}

fn spawn_heartbeat_task<A: AgentApi + 'static>(
    api: Arc<A>,
    shared_state: Arc<Mutex<SharedAgentState>>,
    collect_token: String,
    instance_id: Uuid,
    cancelled: Arc<AtomicBool>,
) -> oneshot::Receiver<Result<Option<HeartbeatReply>, AgentError>> {
    let (result_sender, result_receiver) = oneshot::channel();
    // Dropping the handle detaches a stalled API call on shutdown.
    drop(tokio::task::spawn_blocking(move || {
        let result = run_heartbeat_task(api, shared_state, collect_token, instance_id, cancelled);
        let _ = result_sender.send(result);
    }));
    result_receiver
}

fn run_heartbeat_task<A: AgentApi>(
    api: Arc<A>,
    shared_state: Arc<Mutex<SharedAgentState>>,
    collect_token: String,
    instance_id: Uuid,
    cancelled: Arc<AtomicBool>,
) -> Result<Option<HeartbeatReply>, AgentError> {
    if cancelled.load(Ordering::SeqCst) {
        return Ok(None);
    }
    let (sequence, snapshot_hash) = {
        let mut state = lock_mutex(&shared_state);
        state.sequence += 1;
        (state.sequence, state.snapshot_hash.clone())
    };
    let heartbeat = Heartbeat {
        instance_id,
        sequence,
        snapshot_hash,
        sent_at: Timestamp(OffsetDateTime::now_utc()),
    };
    match api.send_heartbeat(&collect_token, &heartbeat) {
        Ok(reply) => Ok(Some(reply)),
        Err(error) => match handle_api_error(error) {
            Ok(()) => Ok(None),
            Err(error) => Err(error),
        },
    }
}

fn handle_snapshot_task_result(
    result: Result<Result<(), AgentError>, oneshot::error::RecvError>,
) -> Result<(), AgentError> {
    match result {
        Ok(result) => result,
        Err(_) => {
            eprintln!("{API_ERROR_LOG_PREFIX}{AGENT_BACKGROUND_TASK_STOPPED_MESSAGE}");
            Ok(())
        }
    }
}

fn handle_heartbeat_task_result(
    result: Result<Result<Option<HeartbeatReply>, AgentError>, oneshot::error::RecvError>,
) -> Result<Option<HeartbeatReply>, AgentError> {
    match result {
        Ok(result) => result,
        Err(_) => {
            eprintln!("{API_ERROR_LOG_PREFIX}{AGENT_BACKGROUND_TASK_STOPPED_MESSAGE}");
            Ok(None)
        }
    }
}

fn lock_mutex<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn receive_oneshot<T>(
    receiver: &mut Option<oneshot::Receiver<T>>,
) -> Result<T, oneshot::error::RecvError> {
    match receiver.as_mut() {
        Some(inner) => inner.await,
        None => std::future::pending().await,
    }
}

async fn receive_rescan(
    receiver: &mut Option<mpsc::Receiver<RescanTrigger>>,
) -> Option<RescanTrigger> {
    if let Some(inner) = receiver.as_mut() {
        let result = inner.recv().await;
        if result.is_none() {
            *receiver = None;
        }
        return result;
    }
    std::future::pending().await
}

fn handle_api_error(error: ApiError) -> Result<(), AgentError> {
    match error {
        ApiError::Transient(message) => {
            eprintln!("{API_ERROR_LOG_PREFIX}{message}");
            Ok(())
        }
        ApiError::Auth(problem) => Err(AgentError::Api(ApiError::Auth(problem))),
        ApiError::Rejected(problem) => {
            eprintln!("{API_REJECTED_LOG_PREFIX}{problem:?}");
            Ok(())
        }
    }
}

fn convert_to_std_duration(duration: Duration) -> StdDuration {
    StdDuration::try_from(duration).unwrap_or(StdDuration::ZERO)
}

#[cfg(unix)]
fn build_shutdown_signal() -> Result<impl Future<Output = ()> + Send, AgentError> {
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .map_err(|source| AgentError::Signal { source })?;
    let mut interrupt = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())
        .map_err(|source| AgentError::Signal { source })?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
        }
    })
}

#[cfg(not(unix))]
fn build_shutdown_signal() -> Result<impl Future<Output = ()> + Send, AgentError> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}

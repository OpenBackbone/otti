//! The agent snapshot, heartbeat and leaving loop.

use std::future::Future;
use std::time::Duration as StdDuration;

use otti_api::{Heartbeat, HeartbeatReply, Leaving, Timestamp, compute_snapshot_hash};
use time::{Duration, OffsetDateTime};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::api::{AgentApi, AgentApiClient, ApiError};
use crate::config::AgentConfig;
use crate::constant::{
    API_ERROR_LOG_PREFIX, API_REJECTED_LOG_PREFIX, HEARTBEAT_JITTER_PERCENT, PERCENT_MAX,
};
use crate::error::AgentError;
use crate::identity::resolve_agent_identity;
use crate::native_service::NativeServiceCollector;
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
    let native_services = NativeServiceCollector::new(config.native_services.clone());
    let snapshot_builder = SnapshotBuilder::new(
        Box::new(subject),
        identity.identity_weak,
        vec![Box::new(native_services)],
    );
    let mut agent_loop = AgentLoop::new(config, api, state, snapshot_builder, collect_token);
    let shutdown = build_shutdown_signal()?;
    agent_loop.run(shutdown).await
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
    api: A,
    _state: AgentState,
    snapshot_builder: SnapshotBuilder,
    collect_token: String,
    rescan_receiver: Option<mpsc::Receiver<RescanTrigger>>,
}

impl<A: AgentApi> AgentLoop<A> {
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
            api,
            _state: state,
            snapshot_builder,
            collect_token,
        }
    }

    /// Sets the receiver for rescan triggers sent by event watchers.
    pub fn with_rescan_receiver(self, receiver: mpsc::Receiver<RescanTrigger>) -> Self {
        let _ = (self, receiver);
        todo!()
    }

    /// Runs snapshots, heartbeats and leaving until `shutdown` resolves,
    /// returning an error on fatal failures such as rejected authentication.
    pub async fn run<F>(&mut self, shutdown: F) -> Result<(), AgentError>
    where
        F: Future<Output = ()> + Send,
    {
        let instance_id = Uuid::new_v4();
        let mut sequence = 0_u64;
        let mut snapshot_hash = String::new();
        self.send_full_report(instance_id, &mut sequence, &mut snapshot_hash)?;

        let base_heartbeat = Duration::seconds(i64::from(self.config.heartbeat_interval_seconds));
        let snapshot_duration =
            StdDuration::from_secs(u64::from(self.config.snapshot_interval_seconds));
        // Clamp the first heartbeat so an equal snapshot interval cannot run before it.
        let first_heartbeat = std::cmp::min(
            build_jittered_heartbeat_delay(base_heartbeat),
            base_heartbeat,
        );
        let start = tokio::time::Instant::now();
        let mut heartbeat_deadline = start + convert_to_std_duration(first_heartbeat);
        let mut snapshot_deadline = start + snapshot_duration;
        tokio::pin!(shutdown);
        loop {
            tokio::select! {
                biased;
                _ = &mut shutdown => {
                    self.send_leaving_best_effort(instance_id);
                    return Ok(());
                }
                _ = tokio::time::sleep_until(heartbeat_deadline) => {
                    let reply = self.send_heartbeat_message(
                        instance_id,
                        &mut sequence,
                        &snapshot_hash,
                    )?;
                    if let Some(HeartbeatReply { want_snapshot: true }) = reply {
                        self.send_full_report(
                            instance_id,
                            &mut sequence,
                            &mut snapshot_hash,
                        )?;
                        snapshot_deadline = tokio::time::Instant::now() + snapshot_duration;
                    }
                    heartbeat_deadline = tokio::time::Instant::now()
                        + convert_to_std_duration(build_jittered_heartbeat_delay(base_heartbeat));
                }
                _ = tokio::time::sleep_until(snapshot_deadline) => {
                    self.send_full_report(
                        instance_id,
                        &mut sequence,
                        &mut snapshot_hash,
                    )?;
                    snapshot_deadline = tokio::time::Instant::now() + snapshot_duration;
                }
            }
        }
    }

    fn send_full_report(
        &mut self,
        instance_id: Uuid,
        sequence: &mut u64,
        snapshot_hash: &mut String,
    ) -> Result<(), AgentError> {
        *sequence += 1;
        let sent_at = Timestamp(OffsetDateTime::now_utc());
        let report = self
            .snapshot_builder
            .build_report(instance_id, *sequence, sent_at);
        *snapshot_hash = compute_snapshot_hash(&report);
        match self.api.put_report(&self.collect_token, &report) {
            Ok(()) => Ok(()),
            Err(error) => handle_api_error(error),
        }
    }

    fn send_heartbeat_message(
        &mut self,
        instance_id: Uuid,
        sequence: &mut u64,
        snapshot_hash: &str,
    ) -> Result<Option<HeartbeatReply>, AgentError> {
        *sequence += 1;
        let heartbeat = Heartbeat {
            instance_id,
            sequence: *sequence,
            snapshot_hash: snapshot_hash.to_owned(),
            sent_at: Timestamp(OffsetDateTime::now_utc()),
        };
        match self.api.send_heartbeat(&self.collect_token, &heartbeat) {
            Ok(reply) => Ok(Some(reply)),
            Err(error) => match handle_api_error(error) {
                Ok(()) => Ok(None),
                Err(error) => Err(error),
            },
        }
    }

    fn send_leaving_best_effort(&self, instance_id: Uuid) {
        let leaving = Leaving { instance_id };
        if let Err(error) = self.api.send_leaving(&self.collect_token, &leaving) {
            eprintln!("{API_ERROR_LOG_PREFIX}{error}");
        }
    }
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

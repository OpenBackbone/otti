//! The agent snapshot, heartbeat and leaving loop.

use std::future::Future;

use time::Duration;

use crate::api::AgentApi;
use crate::config::AgentConfig;
use crate::error::AgentError;
use crate::snapshot::SnapshotBuilder;
use crate::state::AgentState;

/// Runs one agent process against the configured server.
pub async fn run_agent(config: AgentConfig) -> Result<(), AgentError> {
    let _ = config;
    todo!()
}

/// Builds a heartbeat delay from `interval` with ±20% random jitter.
pub fn build_jittered_heartbeat_delay(interval: Duration) -> Duration {
    let _ = interval;
    todo!()
}

/// The running agent loop with injectable API client and shutdown future.
#[allow(dead_code)]
pub struct AgentLoop<A> {
    config: AgentConfig,
    api: A,
    state: AgentState,
    snapshot_builder: SnapshotBuilder,
    collect_token: String,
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
        let _ = (config, api, state, snapshot_builder, collect_token);
        todo!()
    }

    /// Runs snapshots, heartbeats and leaving until `shutdown` resolves,
    /// returning an error on fatal failures such as rejected authentication.
    pub async fn run<F>(&mut self, shutdown: F) -> Result<(), AgentError>
    where
        F: Future<Output = ()> + Send,
    {
        std::mem::drop(shutdown);
        todo!()
    }
}

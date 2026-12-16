//! Builds the configured collectors and their event watchers for an agent run.

use otti_api::Collector;

use crate::config::AgentConfig;
use crate::docker::DockerEventWatcher;

/// Builds every collector configured on the agent: native services first, then
/// each configured collector in config order.
pub fn build_collectors(config: &AgentConfig) -> Vec<Box<dyn Collector>> {
    let _ = config;
    todo!()
}

/// Builds a Docker event watcher for each configured Docker collector.
pub fn build_docker_event_watchers(config: &AgentConfig) -> Vec<DockerEventWatcher> {
    let _ = config;
    todo!()
}

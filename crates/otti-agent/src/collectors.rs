//! Builds the configured collectors and their event watchers for an agent run.

use otti_api::Collector;

use crate::config::{AgentConfig, CollectorConfig};
use crate::docker::{DockerCollector, DockerEventWatcher};
use crate::fusion::FusionCollector;
use crate::native_service::NativeServiceCollector;

/// Builds every collector configured on the agent: native services first, then
/// each configured collector in config order.
pub fn build_collectors(config: &AgentConfig) -> Vec<Box<dyn Collector>> {
    let mut collectors: Vec<Box<dyn Collector>> = vec![Box::new(NativeServiceCollector::new(
        config.native_services.clone(),
    ))];
    for collector_config in &config.collectors {
        match collector_config {
            CollectorConfig::Docker { .. } => collectors.push(Box::new(DockerCollector::new(
                collector_config.get_docker_socket_path(),
            ))),
            CollectorConfig::Fusion { .. } => collectors.push(Box::new(FusionCollector::new(
                collector_config.get_vmrun_path(),
            ))),
        }
    }
    collectors
}

/// Builds a Docker event watcher for each configured Docker collector.
pub fn build_docker_event_watchers(config: &AgentConfig) -> Vec<DockerEventWatcher> {
    config
        .collectors
        .iter()
        .filter_map(|collector_config| match collector_config {
            CollectorConfig::Docker { .. } => Some(DockerEventWatcher::new(
                collector_config.get_docker_socket_path(),
            )),
            CollectorConfig::Fusion { .. } => None,
        })
        .collect()
}

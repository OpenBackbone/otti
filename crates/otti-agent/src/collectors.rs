//! Builds the configured collectors and their event watchers for an agent run.

use std::path::{Path, PathBuf};

use otti_api::Collector;

use crate::config::{AgentConfig, CollectorConfig};
use crate::constant::{DEFAULT_DOCKER_SOCKET_PATH, VMRUN_COMMAND};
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
            CollectorConfig::Docker { socket } => {
                let socket = socket
                    .clone()
                    .unwrap_or_else(|| PathBuf::from(DEFAULT_DOCKER_SOCKET_PATH));
                collectors.push(Box::new(DockerCollector::new(&socket)));
            }
            CollectorConfig::Fusion { vmrun_path } => {
                let vmrun_path = vmrun_path
                    .clone()
                    .unwrap_or_else(|| PathBuf::from(VMRUN_COMMAND));
                collectors.push(Box::new(FusionCollector::new(vmrun_path)));
            }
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
            CollectorConfig::Docker { socket } => Some(DockerEventWatcher::new(
                socket
                    .as_deref()
                    .unwrap_or(Path::new(DEFAULT_DOCKER_SOCKET_PATH)),
            )),
            CollectorConfig::Fusion { .. } => None,
        })
        .collect()
}

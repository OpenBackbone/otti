//! Native service nodes observed from agent configuration.

use std::collections::BTreeMap;

use otti_api::{CollectError, Collector, Liveness, ObservedNode};

use crate::config::NativeServiceConfig;

/// One native service observed on the agent's host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeServiceNode {
    /// Name of the service.
    pub name: String,
    /// `io.otti.*` labels of the service node.
    pub labels: BTreeMap<String, String>,
}

impl NativeServiceNode {
    /// Builds a native service node from its name and labels.
    pub fn new(name: String, labels: BTreeMap<String, String>) -> Self {
        let _ = (name, labels);
        todo!()
    }
}

impl ObservedNode for NativeServiceNode {
    fn get_key(&self) -> String {
        todo!()
    }

    fn get_kind(&self) -> &str {
        todo!()
    }

    fn get_name(&self) -> &str {
        todo!()
    }

    fn get_liveness(&self) -> Liveness {
        todo!()
    }

    fn get_labels(&self) -> BTreeMap<String, String> {
        todo!()
    }
}

/// Collector that exposes the configured native services as child nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeServiceCollector {
    services: Vec<NativeServiceConfig>,
}

impl NativeServiceCollector {
    /// Builds a collector for the configured native services.
    pub fn new(services: Vec<NativeServiceConfig>) -> Self {
        let _ = services;
        todo!()
    }
}

impl Collector for NativeServiceCollector {
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError> {
        todo!()
    }
}

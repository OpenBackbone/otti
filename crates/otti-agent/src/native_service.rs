//! Native service nodes observed from agent configuration.

use std::collections::BTreeMap;

use otti_api::constant::NODE_KIND_SERVICE;
use otti_api::{CollectError, Collector, Liveness, ObservedNode};

use crate::config::NativeServiceConfig;
use crate::constant::{NATIVE_SERVICE_KEY_PREFIX, SINGLE_NODE_LIVENESS};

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
        Self { name, labels }
    }
}

impl ObservedNode for NativeServiceNode {
    fn get_key(&self) -> String {
        format!("{NATIVE_SERVICE_KEY_PREFIX}{}", self.name)
    }

    fn get_kind(&self) -> &str {
        NODE_KIND_SERVICE
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn get_liveness(&self) -> Liveness {
        SINGLE_NODE_LIVENESS
    }

    fn get_labels(&self) -> BTreeMap<String, String> {
        self.labels.clone()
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
        Self { services }
    }
}

impl Collector for NativeServiceCollector {
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError> {
        let mut nodes: Vec<Box<dyn ObservedNode>> = self
            .services
            .iter()
            .map(|service| {
                let node = NativeServiceNode::new(service.name.clone(), service.labels.clone());
                Box::new(node) as Box<dyn ObservedNode>
            })
            .collect();
        nodes.sort_by_key(|node| node.get_key());
        Ok(nodes)
    }
}

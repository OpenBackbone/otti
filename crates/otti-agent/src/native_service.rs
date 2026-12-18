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
    /// Declared metadata key/value pairs of the service node.
    pub metadata: BTreeMap<String, String>,
}

/// Builds the metadata a native service node reports from its declared
/// metadata.
pub fn build_native_service_metadata(
    declared: &BTreeMap<String, String>,
) -> BTreeMap<String, serde_json::Value> {
    let _ = declared;
    todo!()
}

impl NativeServiceNode {
    /// Builds a native service node from its name, labels and declared
    /// metadata.
    pub fn new(
        name: String,
        labels: BTreeMap<String, String>,
        metadata: BTreeMap<String, String>,
    ) -> Self {
        Self {
            name,
            labels,
            metadata,
        }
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

    fn get_metadata(&self) -> BTreeMap<String, serde_json::Value> {
        if self.metadata.is_empty() {
            return BTreeMap::new();
        }
        build_native_service_metadata(&self.metadata)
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
                let node = NativeServiceNode::new(
                    service.name.clone(),
                    service.labels.clone(),
                    service.metadata.clone(),
                );
                Box::new(node) as Box<dyn ObservedNode>
            })
            .collect();
        nodes.sort_by_key(|node| node.get_key());
        Ok(nodes)
    }
}

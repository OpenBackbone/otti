//! The agent's self subject node.

use std::collections::BTreeMap;

use otti_api::{IdentityKey, Liveness, ObservedNode};

use crate::config::{AgentConfig, AgentKind};
use crate::constant::{AGENT_PLATFORM_METADATA_KEY, SINGLE_NODE_LIVENESS};
use crate::identity::AgentIdentity;

#[cfg(target_os = "linux")]
const CURRENT_PLATFORM: &str = crate::constant::PLATFORM_LINUX;
#[cfg(target_os = "macos")]
const CURRENT_PLATFORM: &str = crate::constant::PLATFORM_MACOS;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
const CURRENT_PLATFORM: &str = "";

/// The self subject node the agent reports as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfNode {
    /// Name of the node.
    pub name: String,
    /// Kind of the node.
    pub kind: AgentKind,
    /// `io.otti.*` labels of the node.
    pub labels: BTreeMap<String, String>,
    /// Declared metadata key/value pairs of the node.
    pub metadata: BTreeMap<String, String>,
    /// Platform metadata value, `linux` or `macos`.
    pub platform: String,
    /// Subject identity keys.
    pub identity_keys: Vec<IdentityKey>,
}

impl SelfNode {
    /// Builds the self subject node from the agent config and resolved
    /// identity.
    pub fn from_config(config: &AgentConfig, identity: &AgentIdentity) -> Self {
        Self {
            name: config.name.clone(),
            kind: config.kind,
            labels: config.labels.clone(),
            metadata: config.metadata.clone(),
            platform: CURRENT_PLATFORM.to_owned(),
            identity_keys: identity.identity_keys.clone(),
        }
    }
}

/// Builds the metadata a self subject node reports from platform and declared
/// metadata.
pub fn build_self_node_metadata(
    platform: &str,
    declared: &BTreeMap<String, String>,
) -> BTreeMap<String, serde_json::Value> {
    let reported = BTreeMap::from([(
        AGENT_PLATFORM_METADATA_KEY.to_owned(),
        serde_json::Value::String(platform.to_owned()),
    )]);
    let converted = otti_api::metadata::convert_declared_metadata(declared);
    otti_api::merge_metadata(&reported, &converted)
}

impl ObservedNode for SelfNode {
    fn get_key(&self) -> String {
        self.name.clone()
    }

    fn get_kind(&self) -> &str {
        self.kind.get_node_kind()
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

    fn get_identity_keys(&self) -> Vec<IdentityKey> {
        self.identity_keys.clone()
    }

    fn get_metadata(&self) -> BTreeMap<String, serde_json::Value> {
        build_self_node_metadata(&self.platform, &self.metadata)
    }
}

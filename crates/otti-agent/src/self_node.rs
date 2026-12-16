//! The agent's self subject node.

use std::collections::BTreeMap;

use otti_api::{IdentityKey, Liveness, ObservedNode};

use crate::config::{AgentConfig, AgentKind};
use crate::identity::AgentIdentity;

/// The self subject node the agent reports as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfNode {
    /// Name of the node.
    pub name: String,
    /// Kind of the node.
    pub kind: AgentKind,
    /// `io.otti.*` labels of the node.
    pub labels: BTreeMap<String, String>,
    /// Platform metadata value, `linux` or `macos`.
    pub platform: String,
    /// Subject identity keys.
    pub identity_keys: Vec<IdentityKey>,
}

impl SelfNode {
    /// Builds the self subject node from the agent config and resolved
    /// identity.
    pub fn from_config(config: &AgentConfig, identity: &AgentIdentity) -> Self {
        let _ = (config, identity);
        todo!()
    }
}

impl ObservedNode for SelfNode {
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

    fn get_identity_keys(&self) -> Vec<IdentityKey> {
        todo!()
    }

    fn get_metadata(&self) -> BTreeMap<String, serde_json::Value> {
        todo!()
    }
}

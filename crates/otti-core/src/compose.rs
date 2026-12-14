//! Docker Compose label names and extraction of a container's compose
//! identity.
//!
//! Label names are copied from `docker/compose` `pkg/api/labels.go`. Compose
//! itself writes `oneoff=True` in mixed case, so the oneoff check compares
//! case-insensitively.

use std::collections::BTreeMap;

use crate::constant::ONEOFF_TRUE;
pub use crate::constant::{
    CONFIG_HASH_LABEL, DEPENDS_ON_LABEL, ONEOFF_LABEL, PROJECT_LABEL, SERVICE_LABEL,
};

/// A container's Compose identity and dependencies, extracted from labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposeInfo {
    /// Compose project name.
    pub project: String,
    /// Compose service name; all replicas share one node.
    pub service: String,
    /// `com.docker.compose.config-hash` value.
    pub config_hash: String,
    /// Parsed `com.docker.compose.depends_on` entries, in label order.
    pub depends_on: Vec<ComposeDependency>,
}

/// One entry of `com.docker.compose.depends_on`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposeDependency {
    /// Service name in the same Compose project.
    pub service: String,
    /// Compose condition, e.g. `service_started` or `service_healthy`.
    pub condition: String,
    /// Whether Compose restarts this service when the dependency restarts.
    pub restart: bool,
}

impl ComposeInfo {
    /// Reads Compose labels from a container's full label map.
    ///
    /// Returns `None` when the container is ignored: it has no
    /// `config-hash`, it is a one-off (`oneoff=True`), or it lacks the
    /// `project`/`service` labels needed for a node ID.
    pub fn from_labels(labels: &BTreeMap<String, String>) -> Option<ComposeInfo> {
        let _ = (labels, ONEOFF_TRUE);
        todo!()
    }
}

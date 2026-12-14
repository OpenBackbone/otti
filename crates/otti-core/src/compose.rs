//! Docker Compose label names and extraction of a container's compose
//! identity.
//!
//! Label names are copied from `docker/compose` `pkg/api/labels.go`. Compose
//! itself writes `oneoff=True` in mixed case, so the oneoff check compares
//! case-insensitively.

use std::collections::BTreeMap;

pub use crate::constant::{
    CONFIG_HASH_LABEL, DEPENDS_ON_LABEL, ONEOFF_LABEL, PROJECT_LABEL, SERVICE_LABEL,
};
use crate::constant::{
    DEPENDS_ON_ENTRY_SEPARATOR, DEPENDS_ON_FIELD_COUNT, DEPENDS_ON_FIELD_SEPARATOR,
    DEPENDS_ON_RESTART_TRUE, ONEOFF_TRUE,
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
        if labels
            .get(ONEOFF_LABEL)
            .is_some_and(|value| value.eq_ignore_ascii_case(ONEOFF_TRUE))
        {
            return None;
        }
        let config_hash = labels.get(CONFIG_HASH_LABEL)?.clone();
        let project = labels.get(PROJECT_LABEL)?.clone();
        let service = labels.get(SERVICE_LABEL)?.clone();
        let depends_on = labels
            .get(DEPENDS_ON_LABEL)
            .map(|value| parse_dependencies(value))
            .unwrap_or_default();
        Some(ComposeInfo {
            project,
            service,
            config_hash,
            depends_on,
        })
    }
}

/// Parses the comma-separated entries of `com.docker.compose.depends_on`.
fn parse_dependencies(value: &str) -> Vec<ComposeDependency> {
    value
        .split(DEPENDS_ON_ENTRY_SEPARATOR)
        .filter(|entry| !entry.is_empty())
        .filter_map(parse_dependency)
        .collect()
}

/// Parses one `service:condition:restart` entry, ignoring malformed ones.
fn parse_dependency(entry: &str) -> Option<ComposeDependency> {
    let mut fields = entry.splitn(DEPENDS_ON_FIELD_COUNT, DEPENDS_ON_FIELD_SEPARATOR);
    let service = fields.next().filter(|service| !service.is_empty())?;
    let condition = fields.next().unwrap_or_default();
    let restart = fields
        .next()
        .is_some_and(|restart| restart.eq_ignore_ascii_case(DEPENDS_ON_RESTART_TRUE));
    Some(ComposeDependency {
        service: service.to_owned(),
        condition: condition.to_owned(),
        restart,
    })
}

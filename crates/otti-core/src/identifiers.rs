//! Internal node IDs and public ID helpers.

use std::fmt;

use otti_api::{NodeId, ReporterId};

use crate::constant::{
    CHILD_KEY_SEPARATOR, CONTAINER_CHILD_PREFIX, ID_SEGMENT_SEPARATOR, SERVICE_CHILD_PREFIX,
    VM_CHILD_PREFIX,
};

/// The child part of an internal node ID.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChildKey {
    /// A VM as reported by its hypervisor.
    Vm {
        /// The hypervisor's local VM ID.
        local_id: String,
    },
    /// One Compose service (all replicas) as reported by its host.
    Container {
        /// Compose project name.
        project: String,
        /// Compose service name.
        service: String,
    },
    /// A native service declared in the agent config.
    Service {
        /// Service name, unique on its host.
        name: String,
    },
}

impl fmt::Display for ChildKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChildKey::Vm { local_id } => write!(formatter, "{}{local_id}", VM_CHILD_PREFIX),
            ChildKey::Container { project, service } => write!(
                formatter,
                "{}{project}{}{service}",
                CONTAINER_CHILD_PREFIX, ID_SEGMENT_SEPARATOR
            ),
            ChildKey::Service { name } => write!(formatter, "{}{name}", SERVICE_CHILD_PREFIX),
        }
    }
}

/// Internal node ID for `reporter`'s own node or one of its direct children.
pub fn build_node_id(reporter: &ReporterId, child: Option<&ChildKey>) -> NodeId {
    let mut id = reporter.0.clone();
    if let Some(child) = child {
        id.push_str(CHILD_KEY_SEPARATOR);
        id.push_str(&child.to_string());
    }
    NodeId(id)
}

/// Public ID of a reporter's own node: the reporter's configured name.
pub fn build_subject_public_id(name: &str) -> String {
    name.to_owned()
}

/// Public ID of an agentless VM: its hypervisor name.
pub fn build_vm_public_id(name: &str) -> String {
    name.to_owned()
}

/// Public ID of a Compose service: `<host>/<project>/<service>`.
pub fn build_container_public_id(host_public_id: &str, project: &str, service: &str) -> String {
    [host_public_id, project, service].join(ID_SEGMENT_SEPARATOR)
}

/// Public ID of a native service: `<host>/<name>`.
pub fn build_service_public_id(host_public_id: &str, name: &str) -> String {
    [host_public_id, name].join(ID_SEGMENT_SEPARATOR)
}

/// Public ID of a route node: its hostname.
pub fn build_route_public_id(hostname: &str) -> String {
    hostname.to_owned()
}

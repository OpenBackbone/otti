//! Internal node IDs and public ID helpers.
//!
//! Internal IDs are deterministic: the owning reporter's ID plus an optional
//! child key. Public IDs are human-readable and built relative to the hosting
//! node's public ID.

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
    /// `vm:<local_id>`, `ctr:<project>/<service>`, `svc:<name>`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChildKey::Vm { local_id } => write!(f, "{}{local_id}", VM_CHILD_PREFIX),
            ChildKey::Container { project, service } => write!(
                f,
                "{}{project}{}{service}",
                CONTAINER_CHILD_PREFIX, ID_SEGMENT_SEPARATOR
            ),
            ChildKey::Service { name } => write!(f, "{}{name}", SERVICE_CHILD_PREFIX),
        }
    }
}

/// Internal node ID for `reporter`'s own node (`child == None`) or one of its
/// direct children.
///
/// Format: `<reporter>` for the subject, `<reporter>#<ChildKey>` for a child.
/// `#` does not appear in any child key, so reporter plus child stays
/// unambiguous for the reporter IDs Otti issues.
pub fn node_id(reporter: &ReporterId, child: Option<&ChildKey>) -> NodeId {
    let _ = (reporter, child, CHILD_KEY_SEPARATOR);
    todo!()
}

/// Public ID of a reporter's own node: the reporter's configured name.
pub fn subject_public_id(name: &str) -> String {
    let _ = name;
    todo!()
}

/// Public ID of an agentless VM: its hypervisor name.
pub fn vm_public_id(name: &str) -> String {
    let _ = name;
    todo!()
}

/// Public ID of a Compose service: `<host>/<project>/<service>`.
pub fn container_public_id(host_public_id: &str, project: &str, service: &str) -> String {
    let _ = (host_public_id, project, service, ID_SEGMENT_SEPARATOR);
    todo!()
}

/// Public ID of a native service: `<host>/<name>`.
pub fn service_public_id(host_public_id: &str, name: &str) -> String {
    let _ = (host_public_id, name, ID_SEGMENT_SEPARATOR);
    todo!()
}

/// Public ID of a route node: its hostname.
pub fn route_public_id(hostname: &str) -> String {
    let _ = hostname;
    todo!()
}

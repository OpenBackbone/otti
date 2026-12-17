//! The node shape the wire carries and the traits that produce it.
//!
//! Every kind of node implements [`ObservedNode`], so a new kind is one
//! implementation and nothing in the core changes. The server never sees a
//! trait: it reads [`ReportedNode`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// One node as a collector observed it, the input of a report.
pub trait ObservedNode: Send + Sync {
    /// Stable key of the node, unique within its reporter's report.
    fn get_key(&self) -> String;

    /// Kind of the node; well-known values are the `NODE_KIND_*` constants.
    fn get_kind(&self) -> &str;

    /// Name of the node inside its group.
    fn get_name(&self) -> &str;

    /// How many of its instances run.
    fn get_liveness(&self) -> Liveness;

    /// `io.otti.*` labels of the node.
    fn get_labels(&self) -> BTreeMap<String, String>;

    /// Group the node belongs to, e.g. a Compose project; `None` for a bare node.
    fn get_group(&self) -> Option<&str> {
        None
    }

    /// Identities that let the server merge this node with the same node
    /// reported elsewhere.
    fn get_identity_keys(&self) -> Vec<IdentityKey> {
        Vec::new()
    }

    /// Names of the siblings this node starts after.
    fn get_starts_after(&self) -> Vec<String> {
        Vec::new()
    }

    /// Free-form JSON about the node, namespaced by its producer.
    fn get_metadata(&self) -> BTreeMap<String, serde_json::Value> {
        BTreeMap::new()
    }

    /// Converts the observed node to the one shape a report carries.
    fn build_reported_node(&self) -> ReportedNode {
        ReportedNode {
            key: self.get_key(),
            kind: self.get_kind().to_owned(),
            name: self.get_name().to_owned(),
            group: self.get_group().map(str::to_owned),
            liveness: self.get_liveness(),
            identity_keys: self.get_identity_keys(),
            starts_after: self.get_starts_after(),
            labels: self.get_labels(),
            metadata: self.get_metadata(),
        }
    }
}

/// Produces the nodes one runtime or inventory observes.
pub trait Collector: Send + Sync {
    /// Every node the collector currently sees; none of them reports children.
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError>;
}

/// Why a collector could not produce its nodes.
#[derive(Debug, thiserror::Error)]
pub enum CollectError {
    /// The runtime or inventory the collector reads is unavailable.
    #[error("collector source unavailable: {0}")]
    Unavailable(String),
    /// The source answered with data the collector could not read.
    #[error("collector source returned unreadable data: {0}")]
    Unreadable(String),
}

/// An identity a collector read from a node; a strong key merges two reports on
/// a unique match, a weak key only proposes the merge.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum IdentityKey {
    /// SMBIOS system UUID of a machine or VM.
    SmbiosUuid(Uuid),
    /// Serial number of a device, e.g. a router or a KVM.
    Serial(String),
    /// MAC address of a NIC.
    MacAddress(String),
}

impl IdentityKey {
    /// Whether a unique match on this key merges two nodes without asking.
    pub fn is_strong(&self) -> bool {
        match self {
            IdentityKey::SmbiosUuid(_) | IdentityKey::Serial(_) => true,
            IdentityKey::MacAddress(_) => false,
        }
    }
}

/// How many instances of a node run.
///
/// A struct, not an enum: every kind answers the same three questions, so the
/// wire keeps one shape without a tag, and a replicated container differs from
/// a machine only in its counts.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema,
)]
#[serde(deny_unknown_fields)]
pub struct Liveness {
    /// Whether any instance runs.
    pub running: bool,
    /// Number of instances; one for a node that can't be replicated.
    pub replicas: u32,
    /// Number of instances that run.
    pub running_replicas: u32,
}

/// One node as the wire carries it; a report's subject or one of its children.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReportedNode {
    /// Stable key of the node within its reporter's report.
    pub key: String,
    /// Open kind string; the well-known values are the `NODE_KIND_*` constants.
    pub kind: String,
    /// Name of the node inside its group.
    pub name: String,
    /// Group the node belongs to; the public ID takes a default for `None`.
    pub group: Option<String>,
    /// How many of its instances run.
    pub liveness: Liveness,
    /// Identities of the node, canonical as its collector read them.
    pub identity_keys: Vec<IdentityKey>,
    /// Names of the siblings this node starts after.
    pub starts_after: Vec<String>,
    /// `io.otti.*` labels of the node.
    pub labels: BTreeMap<String, String>,
    /// Free-form JSON that Otti stores and returns without interpreting it.
    #[schema(value_type = Object)]
    pub metadata: BTreeMap<String, serde_json::Value>,
}

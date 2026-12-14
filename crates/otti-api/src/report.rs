//! What reporters send: snapshots, heartbeats and goodbyes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::Timestamp;

/// The only report format this version accepts.
pub const REPORT_FORMAT: u32 = 1;

/// Who sent a report: the node identity bound to the caller's token.
///
/// Never read from a payload. The server stamps it from the token (M2); in
/// the core it is a separate argument.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema)]
#[schema(value_type = String)]
pub struct ReporterId(pub String);

/// A full snapshot from one reporter: itself plus the nodes it hosts
/// directly. It replaces the reporter's previous report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Report {
    /// Must be [`REPORT_FORMAT`].
    pub format: u32,
    /// Random per agent process; a new value supersedes the previous one.
    pub instance_id: Uuid,
    /// Increases with every message from this instance.
    pub seq: u64,
    /// The reporter's clock. Used only for the clock-skew warning.
    pub sent_at: Timestamp,
    /// Set by proxy reporters (agentless devices) only; agents use heartbeats.
    pub ttl_s: Option<u32>,
    /// The reporter's own node.
    pub subject: Subject,
    /// Nodes the reporter hosts directly. They have no children of their own.
    pub children: Vec<Child>,
}

/// The reporter's own node.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    /// From the agent config; the hostname by default. Becomes the public ID.
    pub name: String,
    /// What the reporter runs on.
    pub kind: SubjectKind,
    /// The identity is a random persisted ID, not derived from a machine ID.
    pub identity_weak: bool,
    /// Raw SMBIOS `product_uuid` as read in the guest; VMs only.
    pub system_uuid: Option<String>,
    /// NIC MAC addresses, used only to propose a VM ↔ host match.
    pub macs: Vec<String>,
    /// `io.otti.*` labels on the node itself.
    pub labels: BTreeMap<String, String>,
    /// Native services declared in the agent config.
    pub services: Vec<NativeService>,
}

/// Kind of a reporter's own node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubjectKind {
    /// A physical machine.
    Machine,
    /// A virtual machine running its own agent.
    Vm,
    /// An agentless device reported by a proxy.
    Device,
}

/// A service that runs outside containers, declared in the agent config.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NativeService {
    /// Unique on its host. Public ID: `<host>/<name>`.
    pub name: String,
    /// `io.otti.*` labels of the service.
    pub labels: BTreeMap<String, String>,
}

/// A node the reporter hosts directly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Child {
    /// A VM as the hypervisor sees it.
    Vm(VmChild),
    /// One Compose service (all its replicas).
    Container(ContainerChild),
}

/// A VM as its host's hypervisor reports it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct VmChild {
    /// The hypervisor's ID for the VM, unique on this host.
    pub local_id: String,
    /// Display name in the hypervisor.
    pub name: String,
    /// Whether the hypervisor reports it running.
    pub running: bool,
    /// SMBIOS UUID from the hypervisor config (`uuid.bios`, `smbios1`, `<uuid>`).
    pub system_uuid: Option<String>,
    /// MAC addresses of the VM's NICs.
    pub macs: Vec<String>,
}

/// One Compose service as the Docker engine reports it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ContainerChild {
    /// All container labels, including `com.docker.compose.*` and `io.otti.*`.
    pub labels: BTreeMap<String, String>,
    /// Whether any replica runs.
    pub running: bool,
    /// Number of replicas.
    pub replicas: u32,
    /// Number of running replicas.
    pub running_replicas: u32,
}

/// Renews the reporter's lease.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Heartbeat {
    /// The sending agent process.
    pub instance_id: Uuid,
    /// Increases with every message from this instance.
    pub seq: u64,
    /// [`snapshot_hash`](crate::snapshot_hash) of the agent's current snapshot.
    pub snapshot_hash: String,
    /// The reporter's clock. Used only for the clock-skew warning.
    pub sent_at: Timestamp,
}

/// The server's answer to a heartbeat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct HeartbeatReply {
    /// The stored snapshot differs or is missing: send a full report.
    pub want_snapshot: bool,
}

/// A planned shutdown: the reporter becomes `stopped`, not `lost`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Leaving {
    /// Must be the reporter's current instance, or the message is ignored.
    pub instance_id: Uuid,
}

//! What reporters send: snapshots, heartbeats and goodbyes.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::Timestamp;
use crate::node::ReportedNode;

/// Who sent a report: the node identity bound to the caller's token, never
/// read from the payload.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema)]
#[schema(value_type = String)]
#[serde(transparent)]
pub struct ReporterId(pub String);

/// A full snapshot from one reporter: itself plus the nodes it hosts directly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Report {
    /// Must be [`REPORT_FORMAT`](crate::REPORT_FORMAT).
    pub format: u32,
    /// Random per agent process; a new value supersedes the previous one.
    pub instance_id: Uuid,
    /// Increases with every message from this instance.
    pub sequence: u64,
    /// The reporter's clock, used only for the clock-skew warning.
    pub sent_at: Timestamp,
    /// Set by proxy reporters only; its presence marks the report as a proxy.
    pub ttl_seconds: Option<u32>,
    /// The reporter's identity is a random persisted ID, not derived from a
    /// machine ID.
    pub identity_weak: bool,
    /// The reporter's own node.
    pub subject: ReportedNode,
    /// Nodes the reporter hosts directly. They have no children of their own.
    pub children: Vec<ReportedNode>,
}

/// Renews the reporter's lease.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Heartbeat {
    /// The sending agent process.
    pub instance_id: Uuid,
    /// Increases with every message from this instance.
    pub sequence: u64,
    /// [`compute_snapshot_hash`](crate::compute_snapshot_hash) of the agent's
    /// current snapshot.
    pub snapshot_hash: String,
    /// The reporter's clock, used only for the clock-skew warning.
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

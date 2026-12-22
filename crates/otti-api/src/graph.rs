//! What the server computes: nodes, edges, states and rule violations.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::ReporterId;

/// Stable internal node ID: the reporter's identity plus a child key
/// (`vm:<child_key>`, `container:<project>/<service>`, `service:<name>`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema)]
#[schema(value_type = String)]
pub struct NodeId(pub String);

/// The computed map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Graph {
    /// Content hash of the inputs and states; the HTTP `ETag`.
    pub revision: String,
    /// Sorted by public ID, then by internal ID.
    pub nodes: Vec<Node>,
    /// Sorted by `(from, to, kind)`.
    pub edges: Vec<Edge>,
    /// Every rule violation that is not switched off.
    pub violations: Vec<Violation>,
}

/// A resource on the map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Node {
    /// Internal ID.
    pub id: NodeId,
    /// Human ID: `host-a`, `host-a/app/web`, `app.example.test`.
    pub public_id: String,
    /// Other names that look the node up, e.g. a merged VM's host-side name.
    pub aliases: Vec<String>,
    /// Open kind string, as its reporter sent it.
    pub kind: String,
    /// Derived at read time from leases and the host's state.
    pub state: NodeState,
    /// The reporter that owns the node's lease, if any.
    pub reporter: Option<ReporterId>,
    /// Free-form JSON the node's reporter sent; Otti never interprets it.
    #[schema(value_type = Object)]
    pub metadata: BTreeMap<String, serde_json::Value>,
}

/// Liveness of a node.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum NodeState {
    /// Lease valid, or hosted by an alive node.
    Alive,
    /// Said goodbye, or reported not running.
    Stopped,
    /// Lease expired. Means "no evidence", not a confirmed outage.
    Lost,
    /// No evidence, e.g. its host is not alive or a proxy TTL passed.
    Unknown,
    /// Two agent instances claim the node.
    Conflict,
}

/// A typed relation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ToSchema)]
pub struct Edge {
    /// Source node.
    pub from: NodeId,
    /// Target node.
    pub to: NodeId,
    /// Relation type.
    pub kind: EdgeKind,
    /// Free text from an `io.otti.*.note` label.
    pub note: Option<String>,
}

/// Relation type. Impact follows each one from `to` back to `from`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    /// `from` hosts `to`.
    Hosts,
    /// `from` needs `to` (declared in `io.otti.depends_on`).
    DependsOn,
    /// `from` starts after `to` (declared in `starts_after`).
    Startup,
    /// Route `from` ends at `to`.
    RouteDestination,
    /// Route `from` passes through `to`.
    RouteVia,
}

/// Nodes affected when one root fails, excluding the root itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Impact {
    /// Affected nodes, ordered by public ID and deduplicated.
    pub entries: Vec<ImpactEntry>,
}

/// One node affected by the root's failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ImpactEntry {
    /// The affected node.
    pub node: NodeId,
    /// Public ID of the affected node.
    pub public_id: String,
    /// Shortest path from the root to `node`, starting with the root's first
    /// neighbor.
    pub path: Vec<PathStep>,
}

/// One step along an impact path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct PathStep {
    /// Relation type traversed by this step.
    pub edge: EdgeKind,
    /// Node reached by this step.
    pub node: NodeId,
}

/// Why the root query did not identify exactly one node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ImpactError {
    /// The root query matched no node.
    NotFound {
        /// The query that matched nothing.
        query: String,
    },
    /// The root query matched more than one node.
    Ambiguous {
        /// Every node the query matched, sorted by public ID.
        candidates: Vec<NodeId>,
    },
}

/// A broken rule; Otti never fixes it by guessing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Violation {
    /// Stable rule ID, e.g. `ref.dangling`.
    pub rule: String,
    /// Configured severity of the rule.
    pub severity: Severity,
    /// The node the violation is about.
    pub node: Option<NodeId>,
    /// The label key, when a label caused it.
    pub key: Option<String>,
    /// The offending value.
    pub value: Option<String>,
    /// Every candidate, for ambiguous references and identities.
    pub candidates: Vec<String>,
}

/// How much a violation matters; rules configured `off` emit nothing.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Fails a check.
    Error,
    /// Reported, does not fail.
    Warning,
}

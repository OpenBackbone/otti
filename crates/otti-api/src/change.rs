//! Wire types of coordination changes.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{NodeId, PathStep, Timestamp};

/// Lifecycle state of a coordination change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChangeState {
    /// The change is active and its lease has not expired.
    Open,
    /// The owner closed the change.
    Closed,
    /// The change was abandoned explicitly or its lease expired.
    Abandoned,
}

/// One node a change touches, as requested and after resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ChangeTouch {
    /// Touch text as the caller wrote it.
    pub text: String,
    /// Internal ID of the node the text resolved to.
    pub node: NodeId,
}

/// A coordination change reserving the blast radius of the nodes it touches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Change {
    /// Unique change ID.
    pub id: String,
    /// What the change intends to do.
    pub intent: String,
    /// Who is making the change.
    pub actor: String,
    /// Effective state; an expired open lease reads as `abandoned`.
    pub state: ChangeState,
    /// Touched nodes with their resolved internal IDs.
    pub touches: Vec<ChangeTouch>,
    /// ID of the token that opened the change.
    pub owner_token_id: String,
    /// Server time when the change was opened.
    pub opened_at: Timestamp,
    /// Server time after which the change reads as abandoned.
    pub expires_at: Timestamp,
    /// Lease length of the change in seconds.
    pub lease_seconds: u32,
    /// Server time when the change was closed or abandoned explicitly.
    pub closed_at: Option<Timestamp>,
    /// Reason the owner gave to override conflicting open changes.
    pub override_reason: Option<String>,
    /// IDs of open changes this change overrode.
    pub overrides: Vec<String>,
}

/// A node referenced by its internal ID and public ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BlastRadiusNode {
    /// Internal ID of the node.
    pub node: NodeId,
    /// Public ID of the node.
    pub public_id: String,
}

/// One affected node in the blast radius of a touched source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BlastRadiusEntry {
    /// Internal ID of the affected node.
    pub node: NodeId,
    /// Public ID of the affected node.
    pub public_id: String,
    /// Shortest path from the source to the node, starting with the source's
    /// first neighbor.
    pub path: Vec<PathStep>,
}

/// Blast radius grouped under one touched source node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BlastRadiusSource {
    /// Touched node whose failure causes this radius.
    pub source: BlastRadiusNode,
    /// Affected nodes ordered by public ID and internal ID.
    pub entries: Vec<BlastRadiusEntry>,
}

/// Response of `POST /v1/changes`: the opened change with its grouped blast
/// radius.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ChangeOpenResponse {
    /// The opened change.
    #[serde(flatten)]
    pub change: Change,
    /// Blast radius of the touched nodes, grouped by touched source.
    pub blast_radius: Vec<BlastRadiusSource>,
}

/// Request to open a coordination change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeOpenRequest {
    /// What the change intends to do.
    pub intent: String,
    /// Who is making the change.
    pub actor: String,
    /// Public IDs, aliases or internal node IDs the change touches.
    pub touches: Vec<String>,
    /// Lease length in seconds; `None` uses the server default.
    pub lease_seconds: Option<u32>,
    /// Reason for overriding overlapping open changes.
    pub override_reason: Option<String>,
}

/// Request to renew a coordination change's lease.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeRenewRequest {
    /// New lease length in seconds; `None` reuses the change's stored lease.
    pub lease_seconds: Option<u32>,
}

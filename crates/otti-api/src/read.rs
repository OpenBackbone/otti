//! Wire types of the read endpoints: node lookup and label checks.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{Node, Violation};

/// Response of `GET /v1/nodes`: nodes matching the lookup query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct NodeLookup {
    /// Matching nodes, ordered by public ID and internal ID.
    pub nodes: Vec<Node>,
}

/// Request to check candidate labels against the stored graph without
/// storing anything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LabelCheckRequest {
    /// Candidate `io.otti.*` labels.
    pub labels: BTreeMap<String, String>,
    /// Public ID of the host the candidate node runs on, or of the node
    /// itself when it is a host.
    pub host: String,
    /// Group of the candidate node, when it has one.
    pub group: Option<String>,
}

/// Response of `POST /v1/check`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LabelCheckResponse {
    /// Violations the candidate labels would raise, in deterministic order.
    pub violations: Vec<Violation>,
}

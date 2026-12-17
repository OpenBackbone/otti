//! RFC 9457 problem details returned for API errors.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// An error response in the RFC 9457 `application/problem+json` format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Problem {
    /// URI reference identifying the problem type.
    #[serde(rename = "type")]
    pub problem_type: String,
    /// Short human-readable summary of the problem type.
    pub title: String,
    /// HTTP status code of the response.
    pub status: u16,
    /// Explanation specific to this occurrence.
    pub detail: String,
    /// Stable machine-readable Otti error code.
    pub code: String,
    /// Candidate identifiers relevant to an ambiguous request; omitted when
    /// empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<String>,
    /// IDs of open changes a conflicting change overlaps; omitted when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<String>,
}

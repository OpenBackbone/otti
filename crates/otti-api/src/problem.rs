//! RFC 9457 problem details returned for API errors.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// An error response in the RFC 9457 `application/problem+json` format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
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
}

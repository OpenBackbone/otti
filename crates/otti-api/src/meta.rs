//! Versions reported by the metadata endpoint.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// API and server versions reported by `GET /v1/meta`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Meta {
    /// Version of the API.
    pub api_version: String,
    /// Version of the server binary.
    pub server_version: String,
}

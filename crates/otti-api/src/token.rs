//! Token and join wire types.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{ReporterId, Timestamp};

/// Capability granted by a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TokenScope {
    /// Read queries: graph, nodes, impact and label checks.
    Read,
    /// Coordination changes.
    Write,
    /// Report ingestion bound to one reporter.
    Collect,
    /// Token, join-token and identity administration.
    Admin,
    /// Single-use join token, accepted only by `POST /v1/join`.
    Join,
}

/// Request to create a scoped token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TokenCreateRequest {
    /// Scope the token grants; `join` tokens come only from
    /// `POST /v1/join-tokens`.
    pub scope: TokenScope,
    /// Reporter a `collect` token is bound to; required for `collect` and
    /// forbidden for every other scope.
    pub reporter_id: Option<ReporterId>,
    /// Lifetime of the token in seconds; `None` means no expiry.
    pub ttl_seconds: Option<u32>,
}

/// A newly created token, shown once with its secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TokenCreateResponse {
    /// Full token in the `otti_<id>_<secret>` format; shown only in this
    /// response.
    pub token: String,
    /// Secret-free metadata of the created token.
    pub summary: TokenSummary,
}

/// Metadata of a token; never carries the secret or its hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TokenSummary {
    /// Token ID, the first part of the presented token.
    pub id: String,
    /// Scope the token grants.
    pub scope: TokenScope,
    /// Reporter a `collect` token is bound to.
    pub reporter_id: Option<ReporterId>,
    /// Server time when the token was created.
    pub created_at: Timestamp,
    /// Server time after which the token is rejected, if any.
    pub expires_at: Option<Timestamp>,
    /// Server time when a single-use join token was exchanged.
    pub consumed_at: Option<Timestamp>,
    /// Server time when the token was revoked.
    pub revoked_at: Option<Timestamp>,
}

/// Request to create a single-use join token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct JoinTokenCreateRequest {
    /// Lifetime of the join token in seconds; defaults to 15 minutes.
    pub ttl_seconds: Option<u32>,
}

/// Request to exchange a join token for a reporter's `collect` token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct JoinRequest {
    /// Hex node identity hash the new `collect` token is bound to.
    pub identity_hash: String,
}

/// Response to a successful join exchange.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct JoinResponse {
    /// New `collect` token in the `otti_<id>_<secret>` format.
    pub token: String,
    /// Reporter the token is bound to.
    pub reporter_id: ReporterId,
}

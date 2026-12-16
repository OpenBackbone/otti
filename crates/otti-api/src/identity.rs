//! Wire requests of the identity decision endpoints.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::ReporterId;

/// Request to record a confirmed identity link between a self-reporting
/// subject and a host-side child.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct IdentityLinkRequest {
    /// Reporter of the self-reporting subject.
    pub subject_reporter: ReporterId,
    /// Reporter whose report contains the host-side child.
    pub host_reporter: ReporterId,
    /// Key of the matched child in the host's report.
    pub child_key: String,
}

/// Request to resolve a conflicted node lease by accepting one instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConflictResolveRequest {
    /// Reporter whose lease is conflicted.
    pub reporter: ReporterId,
    /// Agent instance to keep as the current instance.
    pub instance_id: Uuid,
}

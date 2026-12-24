//! The one timestamp type on the wire.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// A point in time serialized as RFC 3339, pinned here so the wire format and
/// schema stay independent of the underlying time library.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema,
)]
#[schema(value_type = String, format = DateTime)]
#[serde(transparent)]
pub struct Timestamp(#[serde(with = "time::serde::rfc3339")] pub time::OffsetDateTime);

impl Timestamp {
    /// Returns this timestamp moved forward by `seconds`.
    pub fn add_seconds(self, seconds: u32) -> Timestamp {
        Timestamp(self.0 + time::Duration::seconds(i64::from(seconds)))
    }
}

//! The one timestamp type on the wire.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// A point in time, serialized as RFC 3339 (`2026-12-14T10:00:00Z`).
///
/// A newtype so the wire format and the schema are pinned in one place and
/// the `time` crate can be swapped without touching the API.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema,
)]
#[schema(value_type = String, format = DateTime)]
#[serde(transparent)]
pub struct Timestamp(#[serde(with = "time::serde::rfc3339")] pub time::OffsetDateTime);

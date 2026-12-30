//! Shared constants and helpers for the integration tests.

use otti_api::Timestamp;

// Each test binary uses a different subset of the shared constants.
#[allow(
    dead_code,
    reason = "each test binary uses a different subset of shared test helpers"
)]
pub mod constant;

/// Returns the timestamp at `seconds` since the Unix epoch.
#[allow(
    dead_code,
    reason = "not every integration test binary builds timestamps"
)]
pub fn build_timestamp(seconds: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + time::Duration::seconds(seconds))
}

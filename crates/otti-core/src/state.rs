//! State derivation: liveness is computed at read time from leases and
//! timestamps, never stored.

use otti_api::{NodeState, Timestamp};

use crate::config::Config;
use crate::store::Lease;

/// State of an agent or proxy reporter's own node.
///
/// - When `leases_loaded` is false (the store could not read leases), every
///   reporter is `unknown`, never `lost`.
/// - No lease means no evidence yet: `unknown`.
/// - A lease flagged [`crate::store::LeaseFlag::Conflict`] is `conflict`, regardless of
///   expiry; a lease flagged [`crate::store::LeaseFlag::Leaving`] is `stopped`.
/// - Otherwise the reporter is `alive` while
///   `now <= max(last_seen_at + heartbeat_ttl_s, server_boot + boot_grace_s)`
///   and `lost` after that.
///
/// Proxy reporters have no lease and are passed `lease = None`; callers use
/// [`proxy_state`] for them instead.
pub fn reporter_state(
    lease: Option<&Lease>,
    leases_loaded: bool,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> NodeState {
    let _ = (lease, leases_loaded, now, server_boot, config);
    todo!()
}

/// State of a proxy-reported node: `alive` while `now <= received_at + ttl_s`,
/// then `unknown` (never `lost`).
pub fn proxy_state(received_at: Timestamp, ttl_s: u32, now: Timestamp) -> NodeState {
    let _ = (received_at, ttl_s, now);
    todo!()
}

/// State of a child given whether it reports running and its host's state.
///
/// A child reported not running is `stopped`; otherwise it inherits: `alive`
/// only if its host is `alive`, else `unknown`.
pub fn child_state(running: bool, host: NodeState) -> NodeState {
    let _ = (running, host);
    todo!()
}

//! State derivation: liveness is computed at read time from leases and
//! timestamps, never stored.

use otti_api::{NodeState, Timestamp};
use time::Duration;

use crate::config::Config;
use crate::store::{Lease, LeaseFlag};

/// State of an agent reporter's own node from its lease and the liveness
/// timers.
pub fn derive_reporter_state(
    lease: Option<&Lease>,
    leases_loaded: bool,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> NodeState {
    if !leases_loaded {
        return NodeState::Unknown;
    }
    let Some(lease) = lease else {
        return NodeState::Unknown;
    };
    match lease.flag {
        LeaseFlag::Conflict => NodeState::Conflict,
        LeaseFlag::Leaving => NodeState::Stopped,
        LeaseFlag::None => {
            let heartbeat_expiry =
                lease.last_seen_at.0 + Duration::seconds(config.heartbeat_ttl_seconds.into());
            let boot_expiry = server_boot.0 + Duration::seconds(config.boot_grace_seconds.into());
            match now.0 <= heartbeat_expiry.max(boot_expiry) {
                true => NodeState::Alive,
                false => NodeState::Lost,
            }
        }
    }
}

/// State of a proxy-reported node: `alive` until its TTL passes, then `unknown`.
pub fn derive_proxy_state(received_at: Timestamp, ttl_seconds: u32, now: Timestamp) -> NodeState {
    let expires_at = received_at.0 + Duration::seconds(ttl_seconds.into());
    match now.0 <= expires_at {
        true => NodeState::Alive,
        false => NodeState::Unknown,
    }
}

/// State of a child from whether it reports running and its host's state.
pub fn derive_child_state(running: bool, host: NodeState) -> NodeState {
    match (running, host) {
        (false, _) => NodeState::Stopped,
        (true, NodeState::Alive) => NodeState::Alive,
        (true, NodeState::Stopped | NodeState::Lost | NodeState::Unknown | NodeState::Conflict) => {
            NodeState::Unknown
        }
    }
}

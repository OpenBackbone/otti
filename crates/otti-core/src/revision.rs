//! Content hash of the graph inputs and derived states (the HTTP ETag).

use otti_api::{NodeId, NodeState};

use crate::store::Inputs;

/// SHA-256 (64 lowercase hex characters) over a canonical, deterministic
/// encoding of:
///
/// 1. `(reporter, snapshot_hash)` for every stored report, sorted by
///    `(reporter, snapshot_hash)`;
/// 2. `(node_id, state)` for every node state supplied by the caller, sorted
///    by `(node_id, state)`;
/// 3. `(vm_reporter, host_reporter, local_id, decided_at)` for every identity
///    link, sorted by the tuple.
///
/// Equal inputs and states therefore yield the same revision; a state flip
/// (for example a lease expiring) changes it. `Config` is deliberately not an
/// input, so changing only rule severities does not change the revision.
pub fn revision(inputs: &Inputs, states: &[(NodeId, NodeState)]) -> String {
    let _ = (inputs, states, sha2::Sha256::default());
    todo!()
}

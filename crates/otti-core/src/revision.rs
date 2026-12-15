//! Content hash of the graph inputs and derived states (the HTTP ETag).

use otti_api::{NodeId, NodeState, Timestamp};
use serde::Serialize;
use sha2::{Digest, Sha256};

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
    let mut reports: Vec<(&str, &str)> = inputs
        .reports
        .iter()
        .map(|stored| (stored.reporter.0.as_str(), stored.hash.as_str()))
        .collect();
    reports.sort_unstable();

    let mut states: Vec<(&str, NodeState)> = states
        .iter()
        .map(|(id, state)| (id.0.as_str(), *state))
        .collect();
    states.sort_unstable();

    let mut links: Vec<(&str, &str, &str, Timestamp)> = inputs
        .links
        .iter()
        .map(|link| {
            (
                link.vm_reporter.0.as_str(),
                link.host_reporter.0.as_str(),
                link.local_id.as_str(),
                link.decided_at,
            )
        })
        .collect();
    links.sort_unstable();

    let canonical = RevisionInput {
        reports,
        states,
        links,
    };
    // Only strings and integers remain, so RFC 8785 serialization can't fail.
    let json = serde_jcs::to_vec(&canonical).expect("revision input serializes to canonical JSON");
    base16ct::lower::encode_string(&Sha256::digest(json))
}

/// The three sorted tuples that make up a revision.
#[derive(Serialize)]
struct RevisionInput<'a> {
    reports: Vec<(&'a str, &'a str)>,
    states: Vec<(&'a str, NodeState)>,
    links: Vec<(&'a str, &'a str, &'a str, Timestamp)>,
}

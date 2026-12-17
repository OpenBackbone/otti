//! Content hash of the graph inputs and derived states (the HTTP ETag).

use otti_api::{Change, NodeId, NodeState, Timestamp};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::store::Inputs;

/// SHA-256 in lowercase hex over the stored reports, caller-supplied node
/// states and identity links; rule configuration is deliberately excluded.
pub fn compute_revision(inputs: &Inputs, states: &[(NodeId, NodeState)]) -> String {
    let mut reports: Vec<(&str, &str)> = inputs
        .reports
        .iter()
        .map(|stored| (stored.reporter.0.as_str(), stored.hash.as_str()))
        .collect();
    reports.sort_unstable();

    let mut sorted_states: Vec<(&str, NodeState)> = states
        .iter()
        .map(|(id, state)| (id.0.as_str(), *state))
        .collect();
    sorted_states.sort_unstable();

    let mut links: Vec<(&str, &str, &str, Timestamp)> = inputs
        .links
        .iter()
        .map(|link| {
            (
                link.subject_reporter.0.as_str(),
                link.host_reporter.0.as_str(),
                link.child_key.as_str(),
                link.decided_at,
            )
        })
        .collect();
    links.sort_unstable();

    let canonical = RevisionInput {
        reports,
        states: sorted_states,
        links,
    };
    // Only strings and integers remain, so RFC 8785 serialization can't fail.
    let json = serde_jcs::to_vec(&canonical).expect("revision input serializes to canonical JSON");
    base16ct::lower::encode_string(&Sha256::digest(json))
}

/// SHA-256 in lowercase hex over the effective-open changes, independent of
/// their order.
pub fn compute_change_revision(changes: &[Change]) -> String {
    let mut sorted: Vec<&Change> = changes.iter().collect();
    sorted.sort_by(|left, right| left.id.cmp(&right.id));
    // The change list contains only strings, integers and optionals, so RFC
    // 8785 serialization can't fail.
    let json = serde_jcs::to_vec(&sorted).expect("change list serializes to canonical JSON");
    base16ct::lower::encode_string(&Sha256::digest(json))
}

/// The three sorted tuples that make up a revision.
#[derive(Serialize)]
struct RevisionInput<'a> {
    reports: Vec<(&'a str, &'a str)>,
    states: Vec<(&'a str, NodeState)>,
    links: Vec<(&'a str, &'a str, &'a str, Timestamp)>,
}

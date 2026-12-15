//! Identity matching between self-reporting subjects and host children.

use otti_api::ReporterId;
use petgraph::stable_graph::NodeIndex;

use crate::graph::Build;
use crate::store::Inputs;

/// One potential link between a self-reporting subject and a host's child.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct MatchCandidate {
    /// Reporter of the self-reporting subject.
    pub reporter: ReporterId,
    /// Reporter whose child matched.
    pub host_reporter: ReporterId,
    /// Key of the matched child in the host's report.
    pub child_key: String,
}

/// Identity decision for one self-reporting subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityOutcome {
    /// Exactly one strong-key match or stored link: merge the subject into the
    /// host's child.
    Merge {
        /// Reporter of the self-reporting subject.
        reporter: ReporterId,
        /// Reporter whose child matched.
        host_reporter: ReporterId,
        /// Key of the matched child in the host's report.
        child_key: String,
    },
    /// More than one candidate on either side: emit `identity.conflict` with
    /// every candidate and merge nothing.
    Conflict {
        /// Every candidate link in the ambiguous component, sorted.
        candidates: Vec<MatchCandidate>,
    },
    /// A unique MAC match with no strong key on either side and no stored
    /// link: emit `identity.proposed` with the candidate; do not merge.
    Proposed {
        /// The unique candidate link.
        candidate: MatchCandidate,
    },
}

/// Everything identity matching decides for graph construction.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Matches {
    /// Match outcomes, ordered by reporter ID for deterministic output.
    pub outcomes: Vec<IdentityOutcome>,
    /// Reporters whose report sets `identity_weak`; emit `identity.weak`
    /// (warning) for each reporter node.
    pub weak: Vec<ReporterId>,
}

/// Computes subject ↔ host-child identity matches from stored `inputs`.
///
/// Stored [`crate::store::IdentityLink`]s whose host child still exists are
/// honoured first as confirmed merges, with `local_id` naming the child key;
/// they claim both the reporter and the host child. Remaining subject reporters
/// are matched against unclaimed children of other reporters:
///
/// - A shared strong [`otti_api::IdentityKey`] (exact equality; any node kind)
///   forms a candidate edge. One edge is a merge; more than one edge on either
///   side is a conflict listing every edge, and nothing merges.
/// - Neither side with a strong key: a non-empty intersection of normalized
///   MAC keys ([`otti_api::normalize_mac_address`]) forms a candidate edge.
///   One edge is proposed (merged only when a stored link already covered it);
///   more than one edge is a conflict.
/// - Otherwise the subject stays a root node.
///
/// Reporters whose report sets `identity_weak` are listed in
/// [`Matches::weak`] for the `identity.weak` warning.
pub fn match_identities(inputs: &Inputs) -> Matches {
    let _ = inputs;
    todo!()
}

/// Applies one confirmed subject ↔ host-child merge
/// ([`IdentityOutcome::Merge`]) to `build`.
///
/// The merged node keeps the self-reporter's public ID and reporter, adds the
/// host child's public ID as an alias, takes the host's `Hosts` edge and keeps
/// the state derived from the subject's own lease. The separate host-side child
/// node is removed so the model has one node for the node.
///
/// Returns the merged node's index, or `None` when the subject node, host node
/// or host child node is missing from `build`.
pub(crate) fn apply_merge(
    build: &mut Build,
    reporter: &ReporterId,
    host_reporter: &ReporterId,
    child_key: &str,
) -> Option<NodeIndex> {
    let _ = (build, reporter, host_reporter, child_key);
    todo!()
}

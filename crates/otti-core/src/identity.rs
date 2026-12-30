//! Identity matching between self-reporting subjects and host children.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use otti_api::{
    EdgeKind, IdentityKey, ReportedNode, ReporterId, build_smbios_uuid_variants,
    normalize_mac_address,
};
use petgraph::Direction;
use petgraph::stable_graph::NodeIndex;
use petgraph::visit::EdgeRef;

use crate::graph::{Build, add_edge_once};
use crate::identifiers;
use crate::store::{IdentityLink, Inputs, StoredReport};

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
/// honoured first as confirmed merges, with `child_key` naming the host child;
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
    let reports_by_reporter = collect_reports_by_reporter(inputs);
    let weak = collect_weak_reporters(&reports_by_reporter);

    let mut claimed_reporters = BTreeSet::new();
    let mut claimed_children = BTreeSet::new();
    let mut outcomes = Vec::new();

    for link in collect_sorted_links(inputs) {
        let Some(host_stored) = reports_by_reporter.get(&link.host_reporter) else {
            continue;
        };
        if find_child(host_stored, &link.child_key).is_none() {
            continue;
        }
        let host_child = (link.host_reporter.clone(), link.child_key.clone());
        let already_claimed = claimed_reporters.contains(&link.subject_reporter)
            || claimed_children.contains(&host_child);
        if already_claimed {
            continue;
        }
        claimed_reporters.insert(link.subject_reporter.clone());
        claimed_children.insert(host_child);
        outcomes.push(IdentityOutcome::Merge {
            reporter: link.subject_reporter.clone(),
            host_reporter: link.host_reporter.clone(),
            child_key: link.child_key.clone(),
        });
    }

    let candidate_edges =
        collect_candidate_edges(&reports_by_reporter, &claimed_reporters, &claimed_children);
    outcomes.extend(build_match_outcomes(&candidate_edges));
    sort_outcomes_by_reporter(&mut outcomes);

    Matches { outcomes, weak }
}

/// Applies one confirmed subject ↔ host-child merge
/// ([`IdentityOutcome::Merge`]) to `build`.
///
/// The merged node keeps the self-reporter's public ID and reporter, adds the
/// host child's public ID as an alias, merges the child's metadata, takes the
/// host's `Hosts` edge and the child's `Startup` edges, and keeps the state
/// derived from the subject's own lease. The separate host-side child node is
/// removed so the model has one node for the node.
///
/// Returns the merged node's index, or `None` when the subject node, host node
/// or host child node is missing from `build`.
pub(crate) fn apply_merge(
    build: &mut Build,
    reporter: &ReporterId,
    host_reporter: &ReporterId,
    child_key: &str,
) -> Option<NodeIndex> {
    let subject_id = identifiers::build_node_id(reporter, None);
    let host_id = identifiers::build_node_id(host_reporter, None);
    let child_id = identifiers::build_node_id(host_reporter, Some(child_key));

    let subject_index = *build.by_id.get(&subject_id)?;
    let host_index = *build.by_id.get(&host_id)?;
    let child_index = *build.by_id.get(&child_id)?;

    let child_public_id = build.graph[child_index].public_id.clone();
    let startup_edges = collect_child_startup_edges(build, child_index);
    merge_child_metadata(build, subject_index, child_index);
    let subject_node = &mut build.graph[subject_index];
    let alias_exists = subject_node.aliases.contains(&child_public_id);
    if !alias_exists {
        subject_node.aliases.push(child_public_id);
    }

    move_hosts_edge(build, host_index, child_index, subject_index);
    build.graph.remove_node(child_index);
    build.by_id.remove(&child_id);
    build.merged_children.insert(child_id, subject_id);
    redirect_startup_edges(build, child_index, subject_index, &startup_edges);
    Some(subject_index)
}

/// Captures the `Startup` edges incident to the child before its node is removed.
fn collect_child_startup_edges(
    build: &Build,
    child_index: NodeIndex,
) -> Vec<(NodeIndex, NodeIndex)> {
    let mut edges = Vec::new();
    for direction in [Direction::Incoming, Direction::Outgoing] {
        for edge in build.graph.edges_directed(child_index, direction) {
            if edge.weight().kind == EdgeKind::Startup {
                edges.push((edge.source(), edge.target()));
            }
        }
    }
    edges
}

/// Copies child metadata keys that the subject does not already define.
fn merge_child_metadata(build: &mut Build, subject_index: NodeIndex, child_index: NodeIndex) {
    let child_metadata = build.graph[child_index].metadata.clone();
    let subject_node = &mut build.graph[subject_index];
    for (key, value) in child_metadata {
        subject_node.metadata.entry(key).or_insert(value);
    }
}

/// Moves the host's `Hosts` edge from the child node to the merged subject node.
fn move_hosts_edge(
    build: &mut Build,
    host_index: NodeIndex,
    child_index: NodeIndex,
    subject_index: NodeIndex,
) {
    let hosts_edge = build
        .graph
        .edges_directed(host_index, Direction::Outgoing)
        .find(|edge| edge.target() == child_index && edge.weight().kind == EdgeKind::Hosts)
        .map(|edge| edge.id());
    let hosts_weight = match hosts_edge {
        Some(edge_index) => build.graph.remove_edge(edge_index),
        None => None,
    };
    if let Some(weight) = hosts_weight {
        let edge_exists = build
            .graph
            .find_edge(host_index, subject_index)
            .is_some_and(|edge_index| build.graph[edge_index].kind == EdgeKind::Hosts);
        if !edge_exists {
            build.graph.add_edge(host_index, subject_index, weight);
        }
    }
}

/// Reattaches captured child `Startup` edges to the merged subject node.
fn redirect_startup_edges(
    build: &mut Build,
    child_index: NodeIndex,
    subject_index: NodeIndex,
    edges: &[(NodeIndex, NodeIndex)],
) {
    for (source, target) in edges {
        let source = resolve_merged_endpoint(*source, child_index, subject_index);
        let target = resolve_merged_endpoint(*target, child_index, subject_index);
        add_edge_once(&mut build.graph, source, target, EdgeKind::Startup);
    }
}

/// Replaces the removed child endpoint with the subject that absorbed it.
fn resolve_merged_endpoint(
    index: NodeIndex,
    child_index: NodeIndex,
    subject_index: NodeIndex,
) -> NodeIndex {
    match index == child_index {
        true => subject_index,
        false => index,
    }
}

/// Strength of a candidate identity match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MatchStrength {
    /// A shared strong identity key merges without asking.
    Strong,
    /// A shared MAC address only proposes a merge.
    Weak,
}

/// One candidate match with the strength that produced it.
struct CandidateEdge {
    /// The candidate link.
    candidate: MatchCandidate,
    /// Strength of the identities behind the link.
    strength: MatchStrength,
}

/// A subject or host child endpoint in the candidate match graph.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum IdentityEndpoint {
    /// A self-reporting subject's reporter.
    Subject(ReporterId),
    /// A host reporter and the key of one of its children.
    HostChild(ReporterId, String),
}

/// Indexes stored reports by their reporter.
fn collect_reports_by_reporter(inputs: &Inputs) -> BTreeMap<ReporterId, &StoredReport> {
    inputs
        .reports
        .iter()
        .map(|stored| (stored.reporter.clone(), stored))
        .collect()
}

/// Reporters whose report marks its identity as weak, in reporter order.
fn collect_weak_reporters(
    reports_by_reporter: &BTreeMap<ReporterId, &StoredReport>,
) -> Vec<ReporterId> {
    reports_by_reporter
        .iter()
        .filter(|(_, stored)| stored.report.identity_weak)
        .map(|(reporter, _)| reporter.clone())
        .collect()
}

/// Stored links in deterministic order.
fn collect_sorted_links(inputs: &Inputs) -> Vec<&IdentityLink> {
    let mut links: Vec<&IdentityLink> = inputs.links.iter().collect();
    links.sort_by(|left, right| {
        (&left.subject_reporter, &left.host_reporter, &left.child_key).cmp(&(
            &right.subject_reporter,
            &right.host_reporter,
            &right.child_key,
        ))
    });
    links
}

/// Child with `child_key` in one host's report.
fn find_child<'a>(stored: &'a StoredReport, child_key: &str) -> Option<&'a ReportedNode> {
    stored
        .report
        .children
        .iter()
        .find(|child| child.key == child_key)
}

/// Candidate matches between unclaimed subjects and unclaimed host children.
fn collect_candidate_edges(
    reports_by_reporter: &BTreeMap<ReporterId, &StoredReport>,
    claimed_reporters: &BTreeSet<ReporterId>,
    claimed_children: &BTreeSet<(ReporterId, String)>,
) -> Vec<CandidateEdge> {
    let mut edges = Vec::new();
    for (subject_reporter, subject_stored) in reports_by_reporter {
        let subject_claimed = claimed_reporters.contains(subject_reporter);
        if subject_claimed {
            continue;
        }
        for (host_reporter, host_stored) in reports_by_reporter {
            if host_reporter == subject_reporter {
                continue;
            }
            for child in &host_stored.report.children {
                let host_child = (host_reporter.clone(), child.key.clone());
                let child_claimed = claimed_children.contains(&host_child);
                if child_claimed {
                    continue;
                }
                let Some(strength) = classify_identity_match(&subject_stored.report.subject, child)
                else {
                    continue;
                };
                edges.push(CandidateEdge {
                    candidate: MatchCandidate {
                        reporter: subject_reporter.clone(),
                        host_reporter: host_reporter.clone(),
                        child_key: child.key.clone(),
                    },
                    strength,
                });
            }
        }
    }
    edges
}

/// Classifies one subject ↔ host-child pair as a strong or weak match.
fn classify_identity_match(subject: &ReportedNode, child: &ReportedNode) -> Option<MatchStrength> {
    if shares_strong_identity_key(subject, child) {
        return Some(MatchStrength::Strong);
    }
    let either_has_strong_key = has_strong_identity_key(subject) || has_strong_identity_key(child);
    if either_has_strong_key {
        return None;
    }
    if shares_normalized_mac_address(subject, child) {
        return Some(MatchStrength::Weak);
    }
    None
}

/// Whether `node` carries any strong identity key.
fn has_strong_identity_key(node: &ReportedNode) -> bool {
    node.identity_keys.iter().any(IdentityKey::is_strong)
}

/// Whether the two nodes share any strong identity key.
fn shares_strong_identity_key(subject: &ReportedNode, child: &ReportedNode) -> bool {
    subject.identity_keys.iter().any(|subject_key| {
        let subject_is_strong = subject_key.is_strong();
        subject_is_strong
            && child.identity_keys.iter().any(|child_key| {
                let child_is_strong = child_key.is_strong();
                child_is_strong && identity_keys_match(subject_key, child_key)
            })
    })
}

/// Whether two strong identity keys name the same value.
fn identity_keys_match(left: &IdentityKey, right: &IdentityKey) -> bool {
    match (left, right) {
        (IdentityKey::SmbiosUuid(left_uuid), IdentityKey::SmbiosUuid(right_uuid)) => {
            let left_variants = build_smbios_uuid_variants(*left_uuid);
            let right_variants = build_smbios_uuid_variants(*right_uuid);
            left_variants
                .iter()
                .any(|variant| right_variants.contains(variant))
        }
        (IdentityKey::Serial(left_serial), IdentityKey::Serial(right_serial)) => {
            left_serial == right_serial
        }
        _ => false,
    }
}

/// Normalized MAC addresses carried by `node`.
fn collect_normalized_mac_addresses(node: &ReportedNode) -> BTreeSet<String> {
    node.identity_keys
        .iter()
        .filter_map(|key| match key {
            IdentityKey::MacAddress(raw_address) => normalize_mac_address(raw_address),
            _ => None,
        })
        .collect()
}

/// Whether the two nodes share at least one normalized MAC address.
fn shares_normalized_mac_address(subject: &ReportedNode, child: &ReportedNode) -> bool {
    let subject_addresses = collect_normalized_mac_addresses(subject);
    let child_addresses = collect_normalized_mac_addresses(child);
    !subject_addresses.is_disjoint(&child_addresses)
}

/// Builds merge, proposed and conflict outcomes from all candidate edges.
fn build_match_outcomes(edges: &[CandidateEdge]) -> Vec<IdentityOutcome> {
    let mut adjacency: BTreeMap<IdentityEndpoint, Vec<usize>> = BTreeMap::new();
    for (edge_index, edge) in edges.iter().enumerate() {
        adjacency
            .entry(build_subject_endpoint(&edge.candidate))
            .or_default()
            .push(edge_index);
        adjacency
            .entry(build_child_endpoint(&edge.candidate))
            .or_default()
            .push(edge_index);
    }
    let endpoints: Vec<IdentityEndpoint> = adjacency.keys().cloned().collect();
    let mut visited_endpoints = BTreeSet::new();
    let mut visited_edges = BTreeSet::new();
    let mut outcomes = Vec::new();
    for start in endpoints {
        let already_visited = visited_endpoints.contains(&start);
        if already_visited {
            continue;
        }
        let mut component_edge_indices = Vec::new();
        let mut queue = VecDeque::new();
        visited_endpoints.insert(start.clone());
        queue.push_back(start);
        while let Some(endpoint) = queue.pop_front() {
            let Some(incident_edges) = adjacency.get(&endpoint) else {
                continue;
            };
            for &edge_index in incident_edges {
                let newly_visited_edge = visited_edges.insert(edge_index);
                if !newly_visited_edge {
                    continue;
                }
                component_edge_indices.push(edge_index);
                let other_endpoint = get_other_endpoint(&edges[edge_index], &endpoint);
                let newly_visited_endpoint = visited_endpoints.insert(other_endpoint.clone());
                if newly_visited_endpoint {
                    queue.push_back(other_endpoint);
                }
            }
        }
        outcomes.push(build_component_outcome(edges, &component_edge_indices));
    }
    outcomes
}

/// Subject endpoint of one candidate link.
fn build_subject_endpoint(candidate: &MatchCandidate) -> IdentityEndpoint {
    IdentityEndpoint::Subject(candidate.reporter.clone())
}

/// Host-child endpoint of one candidate link.
fn build_child_endpoint(candidate: &MatchCandidate) -> IdentityEndpoint {
    IdentityEndpoint::HostChild(candidate.host_reporter.clone(), candidate.child_key.clone())
}

/// The endpoint on the other side of `edge` from `endpoint`.
fn get_other_endpoint(edge: &CandidateEdge, endpoint: &IdentityEndpoint) -> IdentityEndpoint {
    match endpoint {
        IdentityEndpoint::Subject(_) => build_child_endpoint(&edge.candidate),
        IdentityEndpoint::HostChild(_, _) => build_subject_endpoint(&edge.candidate),
    }
}

/// Outcome of one connected component of candidate edges.
fn build_component_outcome(
    edges: &[CandidateEdge],
    component_edge_indices: &[usize],
) -> IdentityOutcome {
    if component_edge_indices.len() == 1 {
        let edge = &edges[component_edge_indices[0]];
        return match edge.strength {
            MatchStrength::Strong => IdentityOutcome::Merge {
                reporter: edge.candidate.reporter.clone(),
                host_reporter: edge.candidate.host_reporter.clone(),
                child_key: edge.candidate.child_key.clone(),
            },
            MatchStrength::Weak => IdentityOutcome::Proposed {
                candidate: edge.candidate.clone(),
            },
        };
    }
    let mut candidates: Vec<MatchCandidate> = component_edge_indices
        .iter()
        .map(|edge_index| edges[*edge_index].candidate.clone())
        .collect();
    candidates.sort();
    IdentityOutcome::Conflict { candidates }
}

/// Orders match outcomes by their subject reporter.
fn sort_outcomes_by_reporter(outcomes: &mut [IdentityOutcome]) {
    outcomes.sort_by(|left, right| get_outcome_reporter(left).cmp(&get_outcome_reporter(right)));
}

/// Subject reporter an outcome belongs to, or its first candidate's reporter.
fn get_outcome_reporter(outcome: &IdentityOutcome) -> Option<&ReporterId> {
    match outcome {
        IdentityOutcome::Merge { reporter, .. } => Some(reporter),
        IdentityOutcome::Proposed { candidate } => Some(&candidate.reporter),
        IdentityOutcome::Conflict { candidates } => {
            candidates.first().map(|candidate| &candidate.reporter)
        }
    }
}

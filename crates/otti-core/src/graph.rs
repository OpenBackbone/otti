//! Graph computation: a pure function of reports, leases, identity decisions,
//! `now` and config.

use std::collections::{BTreeMap, BTreeSet};

use otti_api::constant::METADATA_LABEL_PREFIX;
use otti_api::{
    EdgeKind, Graph, Node, NodeId, NodeState, ReportedNode, ReporterId, Timestamp, Violation,
};
use petgraph::Direction;
use petgraph::stable_graph::{NodeIndex, StableDiGraph};
use petgraph::visit::EdgeRef;
use time::Duration;

use crate::config::Config;
use crate::identifiers;
use crate::identity::{IdentityOutcome, MatchCandidate, Matches, apply_merge, match_identities};
use crate::model::{EdgeWeight, Model};
use crate::revision::compute_revision;
use crate::rules::{RuleId, build_violation};
use crate::state::{derive_child_state, derive_proxy_state, derive_reporter_state};
use crate::store::{Inputs, Lease, StoredReport};

/// Mutable graph state while reports are added.
pub(crate) struct Build {
    pub(crate) graph: StableDiGraph<Node, EdgeWeight>,
    pub(crate) by_id: BTreeMap<NodeId, NodeIndex>,
    pub(crate) violations: Vec<Violation>,
    pub(crate) own_state: BTreeSet<NodeId>,
    pub(crate) subject_ids: BTreeSet<NodeId>,
    pub(crate) leases_loaded: bool,
}

impl Build {
    /// An empty graph and the derived facts its report pass needs.
    fn new(inputs: &Inputs) -> Build {
        Build {
            graph: StableDiGraph::new(),
            by_id: BTreeMap::new(),
            violations: Vec::new(),
            own_state: BTreeSet::new(),
            subject_ids: BTreeSet::new(),
            leases_loaded: inputs.leases.is_some(),
        }
    }
}

/// Returns the effective metadata of `node` from reported metadata and
/// declared labels.
pub fn build_node_metadata(node: &ReportedNode) -> BTreeMap<String, serde_json::Value> {
    otti_api::build_node_metadata(&node.metadata, &node.labels)
}

/// Extracts effective metadata only when the node declares metadata labels,
/// preserving reported metadata for nodes without declarations.
fn extract_node_metadata(node: &ReportedNode) -> BTreeMap<String, serde_json::Value> {
    if node
        .labels
        .keys()
        .any(|key| key.starts_with(METADATA_LABEL_PREFIX))
    {
        return build_node_metadata(node);
    }
    node.metadata.clone()
}

/// Builds the wire graph from stored `inputs` at server time `now`.
pub fn build_graph(
    inputs: &Inputs,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> Graph {
    build_model(inputs, now, server_boot, config).convert_to_wire()
}

/// Builds the in-memory [`Model`] from stored `inputs` at server time `now`;
/// pure, with no clock reads or I/O.
pub fn build_model(
    inputs: &Inputs,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> Model {
    let mut build = Build::new(inputs);

    for stored in collect_reports_by_reporter(inputs) {
        let lease = find_lease(inputs, &stored.reporter);
        let host_public_id = identifiers::build_subject_public_id(&stored.report.subject.name);
        let subject_index = add_subject(
            &mut build,
            stored,
            &host_public_id,
            lease,
            now,
            server_boot,
            config,
        );
        add_children(
            &mut build,
            &stored.reporter,
            &host_public_id,
            subject_index,
            &stored.report.children,
        );
        add_startup_edges(
            &mut build,
            &stored.reporter,
            &host_public_id,
            &stored.report.children,
        );
    }

    merge_identities(inputs, &mut build, config);
    propagate_states(&mut build);
    crate::labels::add_label_edges(inputs, &mut build, config);
    add_duplicate_name_violations(&mut build, config);

    finalize_model(build, inputs)
}

/// Reports in `(reporter, report)` order, so node creation is deterministic.
fn collect_reports_by_reporter(inputs: &Inputs) -> Vec<&StoredReport> {
    let mut reports: Vec<&StoredReport> = inputs.reports.iter().collect();
    reports.sort_by(|left, right| left.reporter.cmp(&right.reporter));
    reports
}

/// The lease of `reporter`, or `None` when leases were not loaded or absent.
fn find_lease<'a>(inputs: &'a Inputs, reporter: &ReporterId) -> Option<&'a Lease> {
    inputs
        .leases
        .as_ref()?
        .iter()
        .find(|lease| &lease.reporter == reporter)
}

/// Adds one reporter's subject node and emits its `clock.skew` violation.
fn add_subject(
    build: &mut Build,
    stored: &StoredReport,
    host_public_id: &str,
    lease: Option<&Lease>,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> NodeIndex {
    let subject = &stored.report.subject;
    let subject_id = identifiers::build_node_id(&stored.reporter, None);
    let node = Node {
        id: subject_id.clone(),
        public_id: host_public_id.to_owned(),
        aliases: Vec::new(),
        kind: subject.kind.clone(),
        state: derive_report_state(stored, lease, build.leases_loaded, now, server_boot, config),
        reporter: Some(stored.reporter.clone()),
        metadata: extract_node_metadata(subject),
    };
    let index = insert_node(&mut build.graph, &mut build.by_id, node);
    build.own_state.insert(subject_id.clone());
    build.subject_ids.insert(subject_id.clone());
    emit_clock_skew(lease, &subject_id, config, &mut build.violations);
    index
}

/// Adds the nodes one report says its reporter hosts.
fn add_children(
    build: &mut Build,
    reporter: &ReporterId,
    host_public_id: &str,
    host_index: NodeIndex,
    children: &[ReportedNode],
) {
    for child in children {
        let id = identifiers::build_node_id(reporter, Some(&child.key));
        let node = build_child_node(
            id,
            identifiers::build_child_public_id(host_public_id, child.group.as_deref(), &child.name),
            child,
        );
        add_child(build, host_index, node);
    }
}

/// A child node: no own reporter; only subjects and merged nodes have one.
fn build_child_node(id: NodeId, public_id: String, child: &ReportedNode) -> Node {
    Node {
        id,
        public_id,
        aliases: Vec::new(),
        kind: child.kind.clone(),
        state: derive_child_placeholder_state(child.liveness.running),
        reporter: None,
        metadata: extract_node_metadata(child),
    }
}

/// Inserts `node` and adds its `Hosts` edge from `host_index`.
fn add_child(build: &mut Build, host_index: NodeIndex, node: Node) -> NodeIndex {
    let child_index = insert_node(&mut build.graph, &mut build.by_id, node);
    add_edge_once(&mut build.graph, host_index, child_index, EdgeKind::Hosts);
    child_index
}

/// Adds `startup` edges from each child to the siblings in its own group that
/// it declares in `starts_after`.
fn add_startup_edges(
    build: &mut Build,
    reporter: &ReporterId,
    _host_public_id: &str,
    children: &[ReportedNode],
) {
    for child in children {
        let dependent_id = identifiers::build_node_id(reporter, Some(&child.key));
        let Some(dependent_index) = build.by_id.get(&dependent_id).copied() else {
            continue;
        };
        for prerequisite_name in &child.starts_after {
            for sibling in children {
                let same_group = sibling.group == child.group;
                let same_name = sibling.name == *prerequisite_name;
                if !same_group || !same_name {
                    continue;
                }
                let prerequisite_id = identifiers::build_node_id(reporter, Some(&sibling.key));
                let Some(prerequisite_index) = build.by_id.get(&prerequisite_id).copied() else {
                    continue;
                };
                add_edge_once(
                    &mut build.graph,
                    dependent_index,
                    prerequisite_index,
                    EdgeKind::Startup,
                );
            }
        }
    }
}

/// State of a reporter's own node, choosing agent or proxy derivation.
fn derive_report_state(
    stored: &StoredReport,
    lease: Option<&Lease>,
    leases_loaded: bool,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> NodeState {
    match stored.report.ttl_seconds {
        Some(ttl_seconds) => derive_proxy_state(stored.received_at, ttl_seconds, now),
        None => derive_reporter_state(lease, leases_loaded, now, server_boot, config),
    }
}

/// Placeholder state of a child before inheritance from its host.
fn derive_child_placeholder_state(running: bool) -> NodeState {
    match running {
        true => NodeState::Unknown,
        false => NodeState::Stopped,
    }
}

/// Emits `clock.skew` for one reporter's lease when it exceeds the configured
/// threshold.
fn emit_clock_skew(
    lease: Option<&Lease>,
    node: &NodeId,
    config: &Config,
    violations: &mut Vec<Violation>,
) {
    if let Some(lease) = lease {
        let skew = lease.last_sent_at.0 - lease.last_seen_at.0;
        if skew.abs() > Duration::seconds(config.clock_skew_seconds.into()) {
            violations.extend(build_violation(
                RuleId::ClockSkew,
                Some(node),
                None,
                None,
                Vec::new(),
                config,
            ));
        }
    }
}

/// Adds `node` unless its internal ID is already present, returning the index.
pub(crate) fn insert_node(
    graph: &mut StableDiGraph<Node, EdgeWeight>,
    by_id: &mut BTreeMap<NodeId, NodeIndex>,
    node: Node,
) -> NodeIndex {
    if let Some(index) = by_id.get(&node.id) {
        return *index;
    }
    let id = node.id.clone();
    let index = graph.add_node(node);
    by_id.insert(id, index);
    index
}

/// Adds an edge unless the same `(from, to, kind)` edge exists.
pub(crate) fn add_edge_once(
    graph: &mut StableDiGraph<Node, EdgeWeight>,
    from: NodeIndex,
    to: NodeIndex,
    kind: EdgeKind,
) {
    let exists = graph
        .find_edge(from, to)
        .is_some_and(|index| graph[index].kind == kind);
    if !exists {
        graph.add_edge(from, to, EdgeWeight { kind, note: None });
    }
}

/// Propagates child state from every node that owns a lease along `Hosts`
/// edges, recursively; a node with its own lease keeps its state.
fn propagate_states(build: &mut Build) {
    let sources: Vec<NodeIndex> = build
        .own_state
        .iter()
        .filter_map(|id| build.by_id.get(id).copied())
        .collect();
    for source in sources {
        let mut visited = BTreeSet::new();
        let mut stack = vec![source];
        visited.insert(source);
        while let Some(host) = stack.pop() {
            let children: Vec<NodeIndex> = build
                .graph
                .edges_directed(host, Direction::Outgoing)
                .filter(|edge| edge.weight().kind == EdgeKind::Hosts)
                .map(|edge| edge.target())
                .collect();
            for child in children {
                if !visited.insert(child) {
                    continue;
                }
                let child_id = build.graph[child].id.clone();
                if !build.own_state.contains(&child_id) {
                    let running = build.graph[child].state != NodeState::Stopped;
                    build.graph[child].state = derive_child_state(running, build.graph[host].state);
                }
                stack.push(child);
            }
        }
    }
}

/// Applies identity matches to `build`: merges confirmed matches and emits
/// `identity.conflict`, `identity.proposed` and `identity.weak`.
fn merge_identities(inputs: &Inputs, build: &mut Build, config: &Config) {
    let Matches { outcomes, weak } = match_identities(inputs);
    for outcome in outcomes {
        match outcome {
            IdentityOutcome::Merge {
                reporter,
                host_reporter,
                child_key,
            } => {
                apply_merge(build, &reporter, &host_reporter, &child_key);
            }
            IdentityOutcome::Conflict { candidates } => {
                let candidates = candidates.iter().map(build_candidate_node_id).collect();
                build.violations.extend(build_violation(
                    RuleId::IdentityConflict,
                    None,
                    None,
                    None,
                    candidates,
                    config,
                ));
            }
            IdentityOutcome::Proposed { candidate } => {
                let node = identifiers::build_node_id(&candidate.reporter, None);
                let candidates = vec![build_candidate_node_id(&candidate)];
                build.violations.extend(build_violation(
                    RuleId::IdentityProposed,
                    Some(&node),
                    None,
                    None,
                    candidates,
                    config,
                ));
            }
        }
    }
    for reporter in &weak {
        let node = identifiers::build_node_id(reporter, None);
        build.violations.extend(build_violation(
            RuleId::IdentityWeak,
            Some(&node),
            None,
            None,
            Vec::new(),
            config,
        ));
    }
}

/// Internal node ID of the host-side child a candidate link points at.
fn build_candidate_node_id(candidate: &MatchCandidate) -> String {
    identifiers::build_node_id(&candidate.host_reporter, Some(&candidate.child_key)).0
}

/// Emits `node.duplicate_name` for every reporter node whose public ID is
/// shared with another reporter node.
fn add_duplicate_name_violations(build: &mut Build, config: &Config) {
    let mut by_public_id: BTreeMap<&str, Vec<&NodeId>> = BTreeMap::new();
    for id in &build.subject_ids {
        if let Some(index) = build.by_id.get(id) {
            by_public_id
                .entry(build.graph[*index].public_id.as_str())
                .or_default()
                .push(id);
        }
    }

    for (public_id, reporter_ids) in by_public_id {
        if reporter_ids.len() <= 1 {
            continue;
        }
        for id in reporter_ids.iter().copied() {
            let candidates = reporter_ids
                .iter()
                .copied()
                .filter(|other| *other != id)
                .map(|other| other.0.clone())
                .collect();
            build.violations.extend(build_violation(
                RuleId::NodeDuplicateName,
                Some(id),
                None,
                Some(public_id),
                candidates,
                config,
            ));
        }
    }
}

/// Sorts violations, records every node state in the revision and returns the
/// model.
fn finalize_model(mut build: Build, inputs: &Inputs) -> Model {
    sort_violations(&mut build.violations);
    let states: Vec<(NodeId, NodeState)> = build
        .by_id
        .iter()
        .map(|(id, index)| (id.clone(), build.graph[*index].state))
        .collect();
    let content_hash = compute_revision(inputs, &states);
    Model::new(build.graph, build.by_id, build.violations, content_hash)
}

/// Orders violations by every field, so repeated builds produce the same JSON.
fn sort_violations(violations: &mut [Violation]) {
    violations.sort_by(|left, right| {
        (
            left.rule.as_str(),
            left.node.as_ref(),
            left.key.as_deref(),
            left.value.as_deref(),
            left.candidates.as_slice(),
        )
            .cmp(&(
                right.rule.as_str(),
                right.node.as_ref(),
                right.key.as_deref(),
                right.value.as_deref(),
                right.candidates.as_slice(),
            ))
    });
}

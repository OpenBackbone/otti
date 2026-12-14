//! Graph computation: a pure function of reports, leases, identity decisions,
//! `now` and config.

use std::collections::{BTreeMap, BTreeSet};

use otti_api::{
    Child, EdgeKind, Graph, Node, NodeId, NodeKind, NodeState, ReporterId, SubjectKind, Timestamp,
    Violation,
};
use petgraph::Direction;
use petgraph::stable_graph::{NodeIndex, StableDiGraph};
use petgraph::visit::EdgeRef;
use time::Duration;

use crate::compose::ComposeInfo;
use crate::config::Config;
use crate::ids::{self, ChildKey};
use crate::model::{EdgeWeight, Model};
use crate::revision::revision;
use crate::rules::{RuleId, violation};
use crate::state::{child_state, proxy_state, reporter_state};
use crate::store::{Inputs, Lease, StoredReport};

/// Mutable graph state while reports are added.
struct Build {
    graph: StableDiGraph<Node, EdgeWeight>,
    by_id: BTreeMap<NodeId, NodeIndex>,
    violations: Vec<Violation>,
    own_state: BTreeSet<NodeId>,
    subject_ids: BTreeSet<NodeId>,
    leases_loaded: bool,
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

/// Builds the graph from stored `inputs` at server time `now`.
///
/// Pure: no clock reads, no I/O, no global state. `server_boot` is the server
/// start time used for the boot grace period. Thin wrapper over
/// [`build_model`] followed by [`Model::to_wire`].
pub fn build_graph(
    inputs: &Inputs,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> Graph {
    build_model(inputs, now, server_boot, config).to_wire()
}

/// Builds the in-memory [`Model`] from stored `inputs` at server time `now`.
///
/// Order of work:
///
/// 1. Index reports by reporter and derive each reporter's state:
///    [`crate::state::reporter_state`] for agents (with `leases: None`
///    producing `unknown`) and [`crate::state::proxy_state`] for proxy
///    reports. Emit `clock.skew` and `identity.weak` for the reporter node.
/// 2. `merge_identities` (PR4): match VM reporters to host `Child::Vm` entries
///    by UUID forms or stored `IdentityLink`s; merged nodes keep the agent's
///    name as public ID, add the host-side VM name as alias, and drop the
///    separate host-side VM node. Emit `identity.conflict` and
///    `identity.proposed`. Not implemented in this PR.
/// 3. Create nodes in the `StableDiGraph` and record each new node's
///    `NodeIndex` in `Model::by_id`: subjects, unmerged host VMs, Compose
///    containers ([`crate::compose::ComposeInfo::from_labels`], ignoring
///    one-off and config-hash-less containers), native services. Public IDs
///    and internal IDs come from [`crate::ids`]. Add `Hosts` edges from the
///    host node to each child; propagate child state along those edges with
///    petgraph (`neighbors_directed(host, Outgoing)` or `visit::Bfs`), a
///    merged VM's own lease winning over inheritance. Add `Startup` edges
///    from Compose `depends_on` within the project, skipping unresolved
///    targets. Emit `node.duplicate_name` for repeated public IDs.
/// 4. `add_label_edges` (PR5): parse `io.otti.*` labels into `DependsOn`,
///    `RouteDestination` and `RouteVia` edges and route nodes; a declared
///    `DependsOn` to a Compose `Startup` target replaces the `Startup` edge.
///    Emit all `label.*`, `ref.*` and `route.duplicate_host` violations. Not
///    implemented in this PR.
/// 5. Record violations deterministically, compute `revision` via
///    [`crate::revision::revision`] over the inputs and every
///    `(NodeId, NodeState)` pair, and return the `Model`. Sorting into wire
///    order happens in [`Model::to_wire`], not here.
///
/// PR6 queries (`lookup`, `impact`, `blast_radius`) are not part of this
/// function: they read the returned [`Model`] through its
/// [`Model::graph`] accessor and petgraph traversals in a separate query
/// module.
pub fn build_model(
    inputs: &Inputs,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> Model {
    let mut build = Build::new(inputs);

    for stored in reports_by_reporter(inputs) {
        let lease = lease_for(inputs, &stored.reporter);
        let subject_index = add_subject(&mut build, stored, lease, now, server_boot, config);
        let containers = add_children(&mut build, stored, subject_index);
        add_startup_edges(&mut build, &stored.reporter, &containers);
    }

    merge_identities(inputs, &mut build, config);
    propagate_states(&mut build);
    add_label_edges(inputs, &mut build, config);
    add_duplicate_name_violations(&mut build, config);

    finish(build, inputs)
}

/// Reports in `(reporter, report)` order, so node creation is deterministic.
fn reports_by_reporter(inputs: &Inputs) -> Vec<&StoredReport> {
    let mut reports: Vec<&StoredReport> = inputs.reports.iter().collect();
    reports.sort_by(|a, b| a.reporter.cmp(&b.reporter));
    reports
}

/// The lease of `reporter`, or `None` when leases were not loaded or absent.
fn lease_for<'a>(inputs: &'a Inputs, reporter: &ReporterId) -> Option<&'a Lease> {
    inputs
        .leases
        .as_ref()?
        .iter()
        .find(|lease| &lease.reporter == reporter)
}

/// Adds one reporter's subject node and its two subject-level violations.
fn add_subject(
    build: &mut Build,
    stored: &StoredReport,
    lease: Option<&Lease>,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> NodeIndex {
    let report = &stored.report;
    let subject_id = ids::node_id(&stored.reporter, None);
    let node = Node {
        id: subject_id.clone(),
        public_id: ids::subject_public_id(&report.subject.name),
        aliases: Vec::new(),
        kind: subject_kind(report.subject.kind),
        state: report_state(stored, lease, build.leases_loaded, now, server_boot, config),
        reporter: Some(stored.reporter.clone()),
    };
    let index = insert_node(&mut build.graph, &mut build.by_id, node);
    build.own_state.insert(subject_id.clone());
    build.subject_ids.insert(subject_id.clone());
    emit_report_violations(stored, lease, &subject_id, config, &mut build.violations);
    index
}

/// Adds one report's VM, container and native-service children, returning the
/// containers so their Compose `depends_on` entries can become `Startup` edges.
fn add_children(
    build: &mut Build,
    stored: &StoredReport,
    subject_index: NodeIndex,
) -> Vec<(NodeIndex, ComposeInfo)> {
    let reporter = &stored.reporter;
    let host_public_id = ids::subject_public_id(&stored.report.subject.name);
    let mut containers = Vec::new();

    for child in &stored.report.children {
        match child {
            Child::Vm(vm) => {
                let id = ids::node_id(
                    reporter,
                    Some(&ChildKey::Vm {
                        local_id: vm.local_id.clone(),
                    }),
                );
                let node = child_node(
                    id,
                    ids::vm_public_id(&vm.name),
                    NodeKind::Vm,
                    child_placeholder(vm.running),
                );
                add_child(build, subject_index, node);
            }
            Child::Container(container) => {
                let Some(info) = ComposeInfo::from_labels(&container.labels) else {
                    continue;
                };
                let id = ids::node_id(
                    reporter,
                    Some(&ChildKey::Container {
                        project: info.project.clone(),
                        service: info.service.clone(),
                    }),
                );
                let node = child_node(
                    id,
                    ids::container_public_id(&host_public_id, &info.project, &info.service),
                    NodeKind::Container,
                    child_placeholder(container.running),
                );
                let index = add_child(build, subject_index, node);
                containers.push((index, info));
            }
        }
    }

    for service in &stored.report.subject.services {
        let id = ids::node_id(
            reporter,
            Some(&ChildKey::Service {
                name: service.name.clone(),
            }),
        );
        let node = child_node(
            id,
            ids::service_public_id(&host_public_id, &service.name),
            NodeKind::Service,
            NodeState::Unknown,
        );
        add_child(build, subject_index, node);
    }

    containers
}

/// A child node: no own reporter; only subjects and merged VMs have one.
fn child_node(id: NodeId, public_id: String, kind: NodeKind, state: NodeState) -> Node {
    Node {
        id,
        public_id,
        aliases: Vec::new(),
        kind,
        state,
        reporter: None,
    }
}

/// Inserts `node` and adds its `Hosts` edge from `host_index`.
fn add_child(build: &mut Build, host_index: NodeIndex, node: Node) -> NodeIndex {
    let child_index = insert_node(&mut build.graph, &mut build.by_id, node);
    add_edge_once(&mut build.graph, host_index, child_index, EdgeKind::Hosts);
    child_index
}

/// Adds Compose `depends_on` startup edges inside one project.
fn add_startup_edges(
    build: &mut Build,
    reporter: &ReporterId,
    containers: &[(NodeIndex, ComposeInfo)],
) {
    for (from, info) in containers {
        for dependency in &info.depends_on {
            let target_id = ids::node_id(
                reporter,
                Some(&ChildKey::Container {
                    project: info.project.clone(),
                    service: dependency.service.clone(),
                }),
            );
            if let Some(target) = build.by_id.get(&target_id).copied() {
                add_edge_once(&mut build.graph, *from, target, EdgeKind::Startup);
            }
        }
    }
}

/// Whether `stored` is a proxy report: its subject is an agentless device, or
/// it carries a proxy TTL.
fn is_proxy(stored: &StoredReport) -> bool {
    stored.report.subject.kind == SubjectKind::Device || stored.report.ttl_s.is_some()
}

/// State of a reporter's own node, choosing agent or proxy derivation.
fn report_state(
    stored: &StoredReport,
    lease: Option<&Lease>,
    leases_loaded: bool,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> NodeState {
    if is_proxy(stored) {
        let ttl_s = stored.report.ttl_s.unwrap_or(config.proxy_ttl_default_s);
        return proxy_state(stored.received_at, ttl_s, now);
    }
    reporter_state(lease, leases_loaded, now, server_boot, config)
}

/// Placeholder state of a running child before inheritance; propagation turns
/// it into `alive` or `unknown` from its host.
fn child_placeholder(running: bool) -> NodeState {
    match running {
        true => NodeState::Unknown,
        false => NodeState::Stopped,
    }
}

/// The wire kind of a reporter's own node.
fn subject_kind(kind: SubjectKind) -> NodeKind {
    match kind {
        SubjectKind::Machine => NodeKind::Machine,
        SubjectKind::Vm => NodeKind::Vm,
        SubjectKind::Device => NodeKind::Device,
    }
}

/// Emits the violations carried by one report: clock skew of its lease and a
/// weak reporter identity.
fn emit_report_violations(
    stored: &StoredReport,
    lease: Option<&Lease>,
    node: &NodeId,
    config: &Config,
    violations: &mut Vec<Violation>,
) {
    if stored.report.subject.identity_weak {
        violations.extend(violation(
            RuleId::IdentityWeak,
            Some(node),
            None,
            None,
            Vec::new(),
            config,
        ));
    }
    if let Some(lease) = lease {
        let skew = lease.last_sent_at.0 - lease.last_seen_at.0;
        if skew.abs() > Duration::seconds(config.clock_skew_s.into()) {
            violations.extend(violation(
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
fn insert_node(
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
fn add_edge_once(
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
/// edges, recursively. A node with its own lease keeps its state.
///
/// PR4 extends `own_state` with merged VM nodes; until then every subject is a
/// source.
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
                    build.graph[child].state = child_state(running, build.graph[host].state);
                }
                stack.push(child);
            }
        }
    }
}

/// PR4 fills this with VM ↔ host identity matching and merging. It is a no-op
/// in PR3 so `build_graph` runs end to end.
fn merge_identities(_inputs: &Inputs, _build: &mut Build, _config: &Config) {}

/// PR5 fills this with `io.otti.*` label parsing, route nodes, the
/// declared-edge-replaces-Startup rule, and label/reference/route violations.
/// Compose `depends_on` startup edges are already added in PR3.
fn add_label_edges(_inputs: &Inputs, _build: &mut Build, _config: &Config) {}

/// Emits `node.duplicate_name` for every reporter node whose public ID is
/// shared with another reporter node. `candidates` lists the other node IDs.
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

    for (public_id, ids) in by_public_id {
        if ids.len() <= 1 {
            continue;
        }
        for id in ids.iter().copied() {
            let candidates = ids
                .iter()
                .copied()
                .filter(|other| *other != id)
                .map(|other| other.0.clone())
                .collect();
            build.violations.extend(violation(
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
fn finish(mut build: Build, inputs: &Inputs) -> Model {
    sort_violations(&mut build.violations);
    let states: Vec<(NodeId, NodeState)> = build
        .by_id
        .iter()
        .map(|(id, index)| (id.clone(), build.graph[*index].state))
        .collect();
    let content_hash = revision(inputs, &states);
    Model::new(build.graph, build.by_id, build.violations, content_hash)
}

/// Orders violations by every field, so repeated builds produce the same JSON.
fn sort_violations(violations: &mut [Violation]) {
    violations.sort_by(|a, b| {
        (
            a.rule.as_str(),
            a.node.as_ref(),
            a.key.as_deref(),
            a.value.as_deref(),
            a.candidates.as_slice(),
        )
            .cmp(&(
                b.rule.as_str(),
                b.node.as_ref(),
                b.key.as_deref(),
                b.value.as_deref(),
                b.candidates.as_slice(),
            ))
    });
}

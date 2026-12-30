//! Label-derived route nodes, edges and duplicate/note violations.

use std::collections::{BTreeMap, BTreeSet};

use otti_api::constant::NODE_KIND_ROUTE;
use otti_api::{EdgeKind, Node, NodeId, NodeState, Violation};
use petgraph::Direction;
use petgraph::stable_graph::{EdgeIndex, NodeIndex, StableDiGraph};
use petgraph::visit::EdgeRef;

use crate::config::Config;
use crate::constant::{HOST_KEY_SUFFIX, ROUTE_NODE_ID_PREFIX};
use crate::graph::{Build, add_edge_once, insert_node};
use crate::identifiers;
use crate::model::{EdgeWeight, Model};
use crate::references::HostContext;
use crate::rules::{RuleId, build_violation};
use crate::store::{Inputs, StoredReport};

use super::parse::{
    Declaration, LabelEntry, build_depends_on_note_key, build_route_key, parse_labels,
};
use super::resolve::{ResolvedDeclaration, ResolvedLabelEntry, append_raw_violations};

/// One route declaration in the duplicate-host checks.
struct RouteDeclarationEntry<'a> {
    context: &'a HostContext,
    alias: &'a str,
    host: &'a str,
}

/// Notes declared for one resolved dependency target.
struct TargetNoteState {
    notes: BTreeSet<String>,
    conflicted: bool,
}

/// Collects each node's parsed labels and parse-time violations in report order.
pub(super) fn collect_label_entries(
    inputs: &Inputs,
    config: &Config,
    merged_children: &BTreeMap<NodeId, NodeId>,
    violations: &mut Vec<Violation>,
) -> Vec<LabelEntry> {
    let mut reports: Vec<&StoredReport> = inputs.reports.iter().collect();
    reports.sort_by(|left, right| left.reporter.cmp(&right.reporter));
    let mut entries = Vec::new();
    for stored in reports {
        let host_public_id = identifiers::build_subject_public_id(&stored.report.subject.name);
        let subject_id = identifiers::build_node_id(&stored.reporter, None);
        let subject_context = HostContext {
            node: Some(resolve_label_owner_id(&subject_id, merged_children)),
            host: host_public_id.clone(),
            group: stored.report.subject.group.clone(),
        };
        append_label_entry(
            &stored.report.subject.labels,
            &subject_context,
            config,
            violations,
            &mut entries,
        );
        for child in &stored.report.children {
            let child_id = identifiers::build_node_id(&stored.reporter, Some(&child.key));
            let child_context = HostContext {
                node: Some(resolve_label_owner_id(&child_id, merged_children)),
                host: host_public_id.clone(),
                group: child.group.clone(),
            };
            append_label_entry(
                &child.labels,
                &child_context,
                config,
                violations,
                &mut entries,
            );
        }
    }
    entries
}

/// Maps a removed host-child node ID to the subject node ID that absorbed it.
fn resolve_label_owner_id(node_id: &NodeId, merged_children: &BTreeMap<NodeId, NodeId>) -> NodeId {
    merged_children
        .get(node_id)
        .cloned()
        .unwrap_or_else(|| node_id.clone())
}

/// Parses one node's labels, recording its parse-time violations.
fn append_label_entry(
    labels: &BTreeMap<String, String>,
    context: &HostContext,
    config: &Config,
    violations: &mut Vec<Violation>,
    entries: &mut Vec<LabelEntry>,
) {
    if labels.is_empty() {
        return;
    }
    let (declarations, raw_violations) = parse_labels(labels);
    append_raw_violations(&raw_violations, context.node.as_ref(), config, violations);
    if declarations.is_empty() {
        return;
    }
    entries.push(LabelEntry {
        context: context.clone(),
        declarations,
    });
}

/// Builds the single entry used by a candidate label check.
pub(super) fn build_label_entries(
    declarations: Vec<Declaration>,
    context: &HostContext,
) -> Vec<LabelEntry> {
    if declarations.is_empty() {
        return Vec::new();
    }
    vec![LabelEntry {
        context: context.clone(),
        declarations,
    }]
}

/// Collects every route declaration in `entries` with its owning context.
fn collect_route_declarations(entries: &[LabelEntry]) -> Vec<RouteDeclarationEntry<'_>> {
    let mut declarations = Vec::new();
    for entry in entries {
        for declaration in &entry.declarations {
            let Declaration::Route { alias, host, .. } = declaration else {
                continue;
            };
            declarations.push(RouteDeclarationEntry {
                context: &entry.context,
                alias: alias.as_str(),
                host: host.as_str(),
            });
        }
    }
    declarations
}

/// Reports a candidate route host that duplicates another declaration.
fn report_route_duplicate(
    declaration: &RouteDeclarationEntry<'_>,
    candidates: Vec<String>,
    config: &Config,
    violations: &mut Vec<Violation>,
) {
    let key = build_route_key(declaration.alias, HOST_KEY_SUFFIX);
    violations.extend(build_violation(
        RuleId::RouteDuplicateHost,
        declaration.context.node.as_ref(),
        Some(&key),
        Some(declaration.host),
        candidates,
        config,
    ));
}

/// Reports a route hostname declared more than once in `entries`.
pub(super) fn emit_route_duplicate_violations(
    entries: &[LabelEntry],
    config: &Config,
    violations: &mut Vec<Violation>,
) {
    let route_declarations = collect_route_declarations(entries);
    let mut declarations_by_host: BTreeMap<&str, Vec<&RouteDeclarationEntry<'_>>> = BTreeMap::new();
    for declaration in &route_declarations {
        declarations_by_host
            .entry(declaration.host)
            .or_default()
            .push(declaration);
    }
    for declarations in declarations_by_host.values() {
        if declarations.len() <= 1 {
            continue;
        }
        for (index, declaration) in declarations.iter().copied().enumerate() {
            let candidates: Vec<String> = declarations
                .iter()
                .enumerate()
                .filter(|(other_index, _)| *other_index != index)
                .filter_map(|(_, other)| other.context.node.as_ref())
                .filter(|other_id| Some(*other_id) != declaration.context.node.as_ref())
                .map(|other_id| other_id.0.clone())
                .collect::<BTreeSet<String>>()
                .into_iter()
                .collect();
            report_route_duplicate(declaration, candidates, config, violations);
        }
    }
}

/// Reports candidate route hosts already declared by another node in `model`.
pub(super) fn emit_model_route_duplicate_violations(
    entries: &[LabelEntry],
    model: &Model,
    config: &Config,
    violations: &mut Vec<Violation>,
) {
    for declaration in collect_route_declarations(entries) {
        let candidates =
            collect_existing_route_owners(model, declaration.host, declaration.context);
        if candidates.is_empty() {
            continue;
        }
        report_route_duplicate(&declaration, candidates, config, violations);
    }
}

/// Owners of an existing route node for `host`, excluding the candidate node.
fn collect_existing_route_owners(model: &Model, host: &str, context: &HostContext) -> Vec<String> {
    let route_id = NodeId(format!("{ROUTE_NODE_ID_PREFIX}{host}"));
    let Some(route_index) = model.get_node_index(&route_id) else {
        return Vec::new();
    };
    let graph = model.get_graph();
    graph
        .edges_directed(route_index, Direction::Outgoing)
        .filter(|edge| edge.weight().kind == EdgeKind::RouteDestination)
        .filter_map(|edge| graph.node_weight(edge.target()))
        .map(|node| node.id.0.clone())
        .filter(|owner_id| context.node.as_ref().map(|node| &node.0) != Some(owner_id))
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect()
}

/// Collects the agreed note per resolved target and reports conflicting notes.
/// A conflicted target gets no edge note.
pub(super) fn collect_depends_on_notes(
    entry: &ResolvedLabelEntry,
    config: &Config,
    violations: &mut Vec<Violation>,
) -> BTreeMap<NodeId, Option<String>> {
    let mut note_states: BTreeMap<NodeId, TargetNoteState> = BTreeMap::new();
    for declaration in &entry.declarations {
        let ResolvedDeclaration::DependsOn {
            alias,
            target: Some(target),
            note: Some(note),
        } = declaration
        else {
            continue;
        };
        let state = note_states
            .entry(target.clone())
            .or_insert_with(|| TargetNoteState {
                notes: BTreeSet::new(),
                conflicted: false,
            });
        if state.notes.contains(note) {
            continue;
        }
        if state.notes.is_empty() {
            state.notes.insert(note.clone());
            continue;
        }
        let candidates: Vec<String> = state.notes.iter().cloned().collect();
        let key = build_depends_on_note_key(alias);
        violations.extend(build_violation(
            RuleId::LabelNoteConflict,
            entry.context.node.as_ref(),
            Some(&key),
            Some(note),
            candidates,
            config,
        ));
        state.notes.insert(note.clone());
        state.conflicted = true;
    }
    note_states
        .into_iter()
        .map(|(target, state)| {
            let note = match state.conflicted {
                true => None,
                false => state.notes.into_iter().next(),
            };
            (target, note)
        })
        .collect()
}

/// Returns the build node index of the entry's owning node, if present.
fn get_owner_index(entry: &ResolvedLabelEntry, build: &Build) -> Option<NodeIndex> {
    let owner_id = entry.context.node.as_ref()?;
    build.by_id.get(owner_id).copied()
}

/// Adds the resolved `DependsOn` edges of one node.
pub(super) fn add_depends_on_edges(
    entry: &ResolvedLabelEntry,
    notes: &BTreeMap<NodeId, Option<String>>,
    build: &mut Build,
) {
    let Some(owner_index) = get_owner_index(entry, build) else {
        return;
    };
    for declaration in &entry.declarations {
        let ResolvedDeclaration::DependsOn {
            target: Some(target_id),
            ..
        } = declaration
        else {
            continue;
        };
        let Some(target_index) = build.by_id.get(target_id).copied() else {
            continue;
        };
        remove_edge_kind(
            &mut build.graph,
            owner_index,
            target_index,
            EdgeKind::Startup,
        );
        let note = notes.get(target_id).cloned().flatten();
        add_edge_with_note(
            &mut build.graph,
            owner_index,
            target_index,
            EdgeKind::DependsOn,
            note,
        );
    }
}

/// Adds route nodes and their destination and intermediary edges.
pub(super) fn add_route_edges(entry: &ResolvedLabelEntry, build: &mut Build) {
    let Some(owner) = get_owner_index(entry, build) else {
        return;
    };
    for declaration in &entry.declarations {
        let ResolvedDeclaration::Route { host, via, note } = declaration else {
            continue;
        };
        let route_id = NodeId(format!("{ROUTE_NODE_ID_PREFIX}{host}"));
        let route_node = Node {
            id: route_id,
            public_id: host.clone(),
            aliases: Vec::new(),
            kind: NODE_KIND_ROUTE.to_owned(),
            state: NodeState::Unknown,
            reporter: None,
            metadata: BTreeMap::new(),
        };
        let route_index = insert_node(&mut build.graph, &mut build.by_id, route_node);
        add_edge_with_note(
            &mut build.graph,
            route_index,
            owner,
            EdgeKind::RouteDestination,
            note.clone(),
        );
        for via_id in via {
            let Some(via_index) = build.by_id.get(via_id).copied() else {
                continue;
            };
            add_edge_with_note(
                &mut build.graph,
                route_index,
                via_index,
                EdgeKind::RouteVia,
                None,
            );
        }
    }
}

/// Removes every edge of `kind` between `from` and `to`.
fn remove_edge_kind(
    graph: &mut StableDiGraph<Node, EdgeWeight>,
    from: NodeIndex,
    to: NodeIndex,
    kind: EdgeKind,
) {
    let matching: Vec<EdgeIndex> = graph
        .edges_directed(from, Direction::Outgoing)
        .filter(|edge| edge.target() == to && edge.weight().kind == kind)
        .map(|edge| edge.id())
        .collect();
    for edge_index in matching {
        graph.remove_edge(edge_index);
    }
}

/// Adds an edge unless it exists, attaching `note` when none is set yet.
fn add_edge_with_note(
    graph: &mut StableDiGraph<Node, EdgeWeight>,
    from: NodeIndex,
    to: NodeIndex,
    kind: EdgeKind,
    note: Option<String>,
) {
    add_edge_once(graph, from, to, kind);
    let Some(note) = note else {
        return;
    };
    let edge_index = graph
        .edges_connecting(from, to)
        .find(|edge| edge.weight().kind == kind)
        .map(|edge| edge.id());
    let Some(edge_index) = edge_index else {
        return;
    };
    if graph[edge_index].note.is_none() {
        graph[edge_index].note = Some(note);
    }
}

//! Queries over a computed [`Model`]: lookup, impact and blast radius.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use otti_api::{EdgeKind, Node, NodeId};
use petgraph::Direction;
use petgraph::stable_graph::{NodeIndex, StableDiGraph};
use petgraph::visit::EdgeRef;

pub use otti_api::{BlastRadiusSource, Impact, ImpactEntry, ImpactError, PathStep};

use crate::model::{EdgeWeight, Model};

/// One affected neighbor reached during an impact walk.
struct AffectedNeighbor {
    /// Graph index of the affected node.
    index: NodeIndex,
    /// Relation kind traversed to reach it.
    kind: EdgeKind,
}

/// Preceding node on the shortest path to a reached node.
struct ImpactParent {
    /// Graph index of the preceding node.
    index: NodeIndex,
    /// Relation kind traversed from the preceding node.
    kind: EdgeKind,
}

/// Returns the IDs of every node whose public ID or alias equals `query`.
pub fn lookup_nodes(model: &Model, query: &str) -> Vec<NodeId> {
    let graph = model.get_graph();
    let mut matched: Vec<&Node> = graph
        .node_weights()
        .filter(|node| node.public_id == query || node.aliases.iter().any(|alias| alias == query))
        .collect();
    matched.sort_by(|left, right| (&left.public_id, &left.id).cmp(&(&right.public_id, &right.id)));
    matched.into_iter().map(|node| node.id.clone()).collect()
}

/// Computes the impact of a failure of the node matched by `root`.
pub fn compute_impact(model: &Model, root: &str) -> Result<Impact, ImpactError> {
    let matched = lookup_nodes(model, root);
    let root_id = match matched.as_slice() {
        [] => {
            return Err(ImpactError::NotFound {
                query: root.to_owned(),
            });
        }
        [node_id] => node_id.clone(),
        candidates => {
            return Err(ImpactError::Ambiguous {
                candidates: candidates.to_vec(),
            });
        }
    };
    let Some(root_index) = model.get_node_index(&root_id) else {
        return Err(ImpactError::NotFound {
            query: root.to_owned(),
        });
    };
    Ok(Impact {
        entries: collect_impact_entries(model, root_index),
    })
}

/// Returns the union of the impacts of `roots` plus the roots themselves.
pub fn compute_blast_radius(model: &Model, roots: &[NodeId]) -> BTreeSet<NodeId> {
    let mut affected = BTreeSet::new();
    for root in roots {
        affected.insert(root.clone());
        let Some(root_index) = model.get_node_index(root) else {
            continue;
        };
        for entry in collect_impact_entries(model, root_index) {
            affected.insert(entry.node);
        }
    }
    affected
}

/// Computes the impact of each root node, grouped per touched source and
/// excluding every touched root from each source's entries. The implementation
/// reuses the existing impact walk and shortest-path reconstruction
/// (`collect_impact_entries`, `build_impact_path`) and groups each touched
/// source's existing [`ImpactEntry`] values directly.
pub fn compute_blast_radius_sources(model: &Model, roots: &[NodeId]) -> Vec<BlastRadiusSource> {
    let touched_roots: BTreeSet<&NodeId> = roots.iter().collect();
    let unique_roots: BTreeSet<NodeId> = roots.iter().cloned().collect();
    let mut sources = Vec::new();
    for root in unique_roots {
        let Some(root_index) = model.get_node_index(&root) else {
            continue;
        };
        let Some(root_node) = model.get_node(&root) else {
            continue;
        };
        let entries = collect_impact_entries(model, root_index)
            .into_iter()
            .filter(|entry| !touched_roots.contains(&entry.node))
            .collect();
        sources.push(BlastRadiusSource {
            node: root,
            public_id: root_node.public_id.clone(),
            entries,
        });
    }
    sources
        .sort_by(|left, right| (&left.public_id, &left.node).cmp(&(&right.public_id, &right.node)));
    sources
}

/// Collects every node reachable from `root_index`, each with its shortest path.
fn collect_impact_entries(model: &Model, root_index: NodeIndex) -> Vec<ImpactEntry> {
    let graph = model.get_graph();
    let mut visited = BTreeSet::from([root_index]);
    let mut queue = VecDeque::from([root_index]);
    let mut parents = BTreeMap::new();
    let mut entries = Vec::new();

    while let Some(current) = queue.pop_front() {
        for neighbor in collect_affected_neighbors(model, current) {
            if !visited.insert(neighbor.index) {
                continue;
            }
            parents.insert(
                neighbor.index,
                ImpactParent {
                    index: current,
                    kind: neighbor.kind,
                },
            );
            let node = graph[neighbor.index].id.clone();
            let public_id = graph[neighbor.index].public_id.clone();
            let path = build_impact_path(graph, &parents, neighbor.index);
            entries.push(ImpactEntry {
                node,
                public_id,
                path,
            });
            queue.push_back(neighbor.index);
        }
    }

    entries.sort_by(|left, right| {
        let left_node = model.get_node(&left.node);
        let right_node = model.get_node(&right.node);
        (left_node.map(|node| node.public_id.as_str()), &left.node)
            .cmp(&(right_node.map(|node| node.public_id.as_str()), &right.node))
    });
    entries
}

/// Returns neighbors affected when `node_index` fails, in deterministic order.
fn collect_affected_neighbors(model: &Model, node_index: NodeIndex) -> Vec<AffectedNeighbor> {
    let graph = model.get_graph();
    let mut neighbors = Vec::new();
    for edge in graph.edges_directed(node_index, Direction::Outgoing) {
        if edge.weight().kind == EdgeKind::Hosts {
            neighbors.push(AffectedNeighbor {
                index: edge.target(),
                kind: EdgeKind::Hosts,
            });
        }
    }
    for edge in graph.edges_directed(node_index, Direction::Incoming) {
        let kind = edge.weight().kind;
        match kind {
            EdgeKind::DependsOn
            | EdgeKind::Startup
            | EdgeKind::RouteDestination
            | EdgeKind::RouteVia => neighbors.push(AffectedNeighbor {
                index: edge.source(),
                kind,
            }),
            EdgeKind::Hosts => {}
        }
    }
    neighbors.sort_by(|left, right| {
        let left_node = &graph[left.index];
        let right_node = &graph[right.index];
        (&left_node.public_id, &left_node.id, left.kind).cmp(&(
            &right_node.public_id,
            &right_node.id,
            right.kind,
        ))
    });
    neighbors
}

/// Reconstructs the shortest path from the root to `node_index`.
fn build_impact_path(
    graph: &StableDiGraph<Node, EdgeWeight>,
    parents: &BTreeMap<NodeIndex, ImpactParent>,
    node_index: NodeIndex,
) -> Vec<PathStep> {
    let mut steps = Vec::new();
    let mut current = node_index;
    while let Some(parent) = parents.get(&current) {
        steps.push(PathStep {
            edge: parent.kind,
            node: graph[current].id.clone(),
        });
        current = parent.index;
    }
    steps.reverse();
    steps
}

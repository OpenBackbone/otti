//! The in-memory graph model used by `build_graph` and later query code.

use std::collections::BTreeMap;

use otti_api::{Edge, EdgeKind, Graph, Node, NodeId, Violation};
use petgraph::stable_graph::{NodeIndex, StableDiGraph};

/// Weight of an edge in [`Model::get_graph`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EdgeWeight {
    /// Relation type.
    pub kind: EdgeKind,
    /// Free text from an `io.otti.*.note` label.
    pub note: Option<String>,
}

/// Borrowed node index shared by label reference resolution against both a
/// finished [`Model`] and the in-progress graph build, which have the same
/// node weights but different surrounding state.
#[derive(Debug, Clone, Copy)]
pub struct NodeLookup<'a> {
    graph: &'a StableDiGraph<Node, EdgeWeight>,
}

impl<'a> NodeLookup<'a> {
    /// Looks up references in the nodes of `graph`.
    pub fn new(graph: &'a StableDiGraph<Node, EdgeWeight>) -> NodeLookup<'a> {
        NodeLookup { graph }
    }

    /// Nodes of the graph, in arbitrary index order.
    pub fn get_nodes(&self) -> impl Iterator<Item = &'a Node> {
        self.graph.node_weights()
    }
}

/// The computed graph before conversion to sorted wire types.
#[derive(Debug, Clone)]
pub struct Model {
    /// Nodes and edges; node weight is the wire [`Node`] with its derived
    /// state already set, edge weight is [`EdgeWeight`].
    graph: StableDiGraph<Node, EdgeWeight>,
    /// Stable internal ID to petgraph index.
    by_id: BTreeMap<NodeId, NodeIndex>,
    /// Every violation not switched off, in deterministic order.
    violations: Vec<Violation>,
    /// Content hash of the inputs and states; the HTTP `ETag`.
    revision: String,
}

impl Model {
    /// Assembles a model from its computed parts.
    pub(crate) fn new(
        graph: StableDiGraph<Node, EdgeWeight>,
        by_id: BTreeMap<NodeId, NodeIndex>,
        violations: Vec<Violation>,
        revision: String,
    ) -> Model {
        Model {
            graph,
            by_id,
            violations,
            revision,
        }
    }

    /// Read-only access to the petgraph graph for queries and tests.
    pub fn get_graph(&self) -> &StableDiGraph<Node, EdgeWeight> {
        &self.graph
    }

    /// Node index for a stable internal ID.
    pub fn get_node_index(&self, id: &NodeId) -> Option<NodeIndex> {
        self.by_id.get(id).copied()
    }

    /// Node for a stable internal ID.
    pub fn get_node(&self, id: &NodeId) -> Option<&Node> {
        self.get_node_index(id)
            .and_then(|index| self.graph.node_weight(index))
    }

    /// Violations not switched off.
    pub fn get_violations(&self) -> &[Violation] {
        &self.violations
    }

    /// Content hash of the inputs and states.
    pub fn get_revision(&self) -> &str {
        &self.revision
    }

    /// Converts the model to the sorted, serializable wire [`Graph`] at the
    /// API edge.
    pub fn convert_to_wire(&self) -> Graph {
        let mut nodes: Vec<Node> = self.graph.node_weights().cloned().collect();
        nodes
            .sort_by(|left, right| (&left.public_id, &left.id).cmp(&(&right.public_id, &right.id)));

        let mut edges: Vec<Edge> = self
            .graph
            .edge_indices()
            .filter_map(|index| {
                let (from, to) = self.graph.edge_endpoints(index)?;
                let weight = self.graph.edge_weight(index)?;
                Some(Edge {
                    from: self.graph[from].id.clone(),
                    to: self.graph[to].id.clone(),
                    kind: weight.kind,
                    note: weight.note.clone(),
                })
            })
            .collect();
        edges.sort_by(|left, right| {
            (&left.from, &left.to, left.kind).cmp(&(&right.from, &right.to, right.kind))
        });

        Graph {
            revision: self.revision.clone(),
            nodes,
            edges,
            violations: self.violations.clone(),
        }
    }
}

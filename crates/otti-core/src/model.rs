//! The in-memory graph model used by `build_graph` and later query code.
//!
//! Nodes and edges live in a petgraph
//! [`StableDiGraph`](petgraph::stable_graph::StableDiGraph) so adjacency,
//! state propagation and PR6 traversals (`lookup`, `impact`, `blast_radius`)
//! all go through one library instead of hand-written adjacency lists.
//! `NodeIndex` stays stable while nodes are added. The wire [`Graph`] is only
//! produced at the edge by [`Model::to_wire`].

use std::collections::BTreeMap;

use otti_api::{EdgeKind, Graph, Node, NodeId, Violation};
use petgraph::stable_graph::{NodeIndex, StableDiGraph};

/// Weight of an edge in [`Model::graph`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EdgeWeight {
    /// Relation type.
    pub kind: EdgeKind,
    /// Free text from an `io.otti.*.note` label.
    pub note: Option<String>,
}

/// The computed graph before conversion to sorted wire types.
///
/// The graph is the source of truth for adjacency: hosting and dependency
/// relations are edges, not maps. `by_id` is only an index from the stable
/// internal ID to petgraph's `NodeIndex`. Violations stay a vector because
/// petgraph has no rules or diagnostics model.
#[derive(Debug, Clone)]
pub struct Model {
    /// Nodes and edges; node weight is the wire [`Node`] with its derived
    /// state already set, edge weight is [`EdgeWeight`].
    graph: StableDiGraph<Node, EdgeWeight>,
    /// ID → petgraph index. A `BTreeMap` is used instead of
    /// `petgraph::graphmap::GraphMap` because `NodeId` owns a `String` and
    /// sorted iteration by ID is required; petgraph has no string-keyed index.
    by_id: BTreeMap<NodeId, NodeIndex>,
    /// Every violation not switched off, in deterministic order.
    violations: Vec<Violation>,
    /// Content hash of the inputs and states; the HTTP `ETag`.
    revision: String,
}

impl Model {
    /// Read-only access to the petgraph graph for queries and tests.
    pub fn graph(&self) -> &StableDiGraph<Node, EdgeWeight> {
        &self.graph
    }

    /// Node index for a stable internal ID.
    pub fn node_index(&self, id: &NodeId) -> Option<NodeIndex> {
        self.by_id.get(id).copied()
    }

    /// Node for a stable internal ID.
    pub fn node(&self, id: &NodeId) -> Option<&Node> {
        self.node_index(id)
            .and_then(|ix| self.graph.node_weight(ix))
    }

    /// Violations not switched off.
    pub fn violations(&self) -> &[Violation] {
        &self.violations
    }

    /// Content hash of the inputs and states.
    pub fn revision(&self) -> &str {
        &self.revision
    }

    /// Converts the model to the sorted, serializable wire [`Graph`] at the
    /// API edge: nodes sorted by `(public_id, id)`, edges sorted by
    /// `(from, to, kind)`.
    pub fn to_wire(&self) -> Graph {
        let _ = (&self.graph, &self.by_id, &self.violations, &self.revision);
        todo!()
    }
}

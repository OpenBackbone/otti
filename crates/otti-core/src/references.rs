//! References in `io.otti.*` labels: parsing and resolution against the graph.
//!
//! The grammar is small enough for std string methods; a parser combinator
//! would add a dependency without removing any complexity.

use otti_api::NodeId;

use crate::model::NodeLookup;

/// A reference written in a label value, before resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    /// Fully qualified container: `svc:<host>/<group>/<name>`.
    Svc {
        /// Public ID of the host node.
        host: String,
        /// Group the container belongs to.
        group: String,
        /// Node name inside the group.
        name: String,
    },
    /// Bare node on a host: `ext:<host>/<name>` names the node in the
    /// default group.
    Ext {
        /// Public ID of the host node.
        host: String,
        /// Bare node name, expanded in the default group.
        name: String,
    },
    /// Host node: `host:<host>`.
    Host {
        /// Public ID or alias of the host node.
        host: String,
    },
    /// Reference without a kind, relative to the referring node: `<name>` in
    /// the owner's group, or `<group>/<name>` on the same host.
    Local {
        /// Group; `None` means the referring node's own group, or the default
        /// group for a bare node.
        group: Option<String>,
        /// Node name inside the group.
        name: String,
    },
}

/// Why a reference string could not be parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ReferenceError {
    /// Wrong segment count, an empty segment, or an empty reference.
    #[error("malformed reference")]
    Malformed,
    /// A `kind:` prefix is not one of `svc:`, `ext:` or `host:`.
    #[error("unknown reference kind")]
    UnknownKind,
}

impl Reference {
    /// Parses one reference from a label value: `svc:<host>/<group>/<name>`,
    /// `ext:<host>/<name>` for a bare node in the default group, `host:<host>`,
    /// or a local `<name>` in the owner's group or `<group>/<name>` on the
    /// same host.
    ///
    /// Segments must be non-empty and the count exact: an unknown `kind:`
    /// prefix is [`ReferenceError::UnknownKind`], any other malformed reference
    /// [`ReferenceError::Malformed`]. Resolution is separate: [`resolve_reference`]
    /// matches public IDs and aliases only.
    pub fn parse_reference(raw_reference: &str) -> Result<Reference, ReferenceError> {
        let _ = raw_reference;
        todo!()
    }
}

/// Who a label set belongs to, for expanding local references and attaching
/// violations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostContext {
    /// The node that owns the labels, when the graph has one. `None` for a
    /// candidate check outside the graph, e.g. the M4 CI extension.
    pub node: Option<NodeId>,
    /// Public ID of the host node the owner runs on, or of the owner itself
    /// when it is a host.
    pub host: String,
    /// Group of the owner, `Some` for a grouped node only.
    pub group: Option<String>,
}

/// Result of matching a [`Reference`] against the graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    /// Exactly one node has the target public ID or alias.
    Resolved(NodeId),
    /// No node has the target public ID or alias.
    Dangling,
    /// More than one node has the target public ID or alias; sorted by ID.
    Ambiguous(Vec<NodeId>),
}

/// Resolves `target` against public IDs and aliases in `nodes`, expanding
/// local references with `context`: `<name>` uses the owner's group or the
/// default group, and `<group>/<name>` uses `context.host`. Never picks among
/// several matches: two or more return [`Resolution::Ambiguous`] with every
/// candidate, sorted by ID.
pub fn resolve_reference(
    target: &Reference,
    context: &HostContext,
    nodes: NodeLookup<'_>,
) -> Resolution {
    let _ = (target, context, nodes);
    todo!()
}

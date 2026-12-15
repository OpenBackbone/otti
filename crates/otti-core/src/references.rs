//! References in `io.otti.*` labels: parsing and resolution against the graph.
//!
//! The grammar is small enough for std string methods; a parser combinator
//! would add a dependency without removing any complexity.

use otti_api::NodeId;

use crate::constant::{
    ID_SEGMENT_SEPARATOR, REFERENCE_KIND_EXTERNAL_PREFIX, REFERENCE_KIND_HOST_PREFIX,
    REFERENCE_KIND_SEPARATOR, REFERENCE_KIND_SERVICE_PREFIX,
};
use crate::identifiers::build_child_public_id;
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
        if let Some(body) = raw_reference.strip_prefix(REFERENCE_KIND_SERVICE_PREFIX) {
            return parse_service_reference(body);
        }
        if let Some(body) = raw_reference.strip_prefix(REFERENCE_KIND_EXTERNAL_PREFIX) {
            return parse_external_reference(body);
        }
        if let Some(body) = raw_reference.strip_prefix(REFERENCE_KIND_HOST_PREFIX) {
            return parse_host_reference(body);
        }
        if raw_reference.contains(REFERENCE_KIND_SEPARATOR) {
            return Err(ReferenceError::UnknownKind);
        }
        parse_local_reference(raw_reference)
    }
}

/// Parses the body of a `svc:` reference: `<host>/<group>/<name>`.
fn parse_service_reference(body: &str) -> Result<Reference, ReferenceError> {
    let Some((host, remainder)) = body.split_once(ID_SEGMENT_SEPARATOR) else {
        return Err(ReferenceError::Malformed);
    };
    let Some((group, name)) = remainder.split_once(ID_SEGMENT_SEPARATOR) else {
        return Err(ReferenceError::Malformed);
    };
    let valid_segments = !host.is_empty()
        && !group.is_empty()
        && !name.is_empty()
        && !name.contains(ID_SEGMENT_SEPARATOR);
    if !valid_segments {
        return Err(ReferenceError::Malformed);
    }
    Ok(Reference::Svc {
        host: host.to_owned(),
        group: group.to_owned(),
        name: name.to_owned(),
    })
}

/// Parses the body of an `ext:` reference: `<host>/<name>`.
fn parse_external_reference(body: &str) -> Result<Reference, ReferenceError> {
    let Some((host, name)) = body.split_once(ID_SEGMENT_SEPARATOR) else {
        return Err(ReferenceError::Malformed);
    };
    let valid_segments =
        !host.is_empty() && !name.is_empty() && !name.contains(ID_SEGMENT_SEPARATOR);
    if !valid_segments {
        return Err(ReferenceError::Malformed);
    }
    Ok(Reference::Ext {
        host: host.to_owned(),
        name: name.to_owned(),
    })
}

/// Parses the body of a `host:` reference: `<host>`.
fn parse_host_reference(body: &str) -> Result<Reference, ReferenceError> {
    let valid = !body.is_empty() && !body.contains(ID_SEGMENT_SEPARATOR);
    if !valid {
        return Err(ReferenceError::Malformed);
    }
    Ok(Reference::Host {
        host: body.to_owned(),
    })
}

/// Parses a local reference: `<name>` or `<group>/<name>`.
fn parse_local_reference(body: &str) -> Result<Reference, ReferenceError> {
    if body.is_empty() {
        return Err(ReferenceError::Malformed);
    }
    match body.split_once(ID_SEGMENT_SEPARATOR) {
        None => Ok(Reference::Local {
            group: None,
            name: body.to_owned(),
        }),
        Some((group, name)) => {
            let valid_segments =
                !group.is_empty() && !name.is_empty() && !name.contains(ID_SEGMENT_SEPARATOR);
            if !valid_segments {
                return Err(ReferenceError::Malformed);
            }
            Ok(Reference::Local {
                group: Some(group.to_owned()),
                name: name.to_owned(),
            })
        }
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
    let public_id = build_reference_public_id(target, context);
    let mut matches: Vec<NodeId> = nodes
        .get_nodes()
        .filter(|node| {
            node.public_id == public_id || node.aliases.iter().any(|alias| alias == &public_id)
        })
        .map(|node| node.id.clone())
        .collect();
    matches.sort();
    match matches.len() {
        0 => Resolution::Dangling,
        1 => Resolution::Resolved(matches.remove(0)),
        _ => Resolution::Ambiguous(matches),
    }
}

/// Expands a reference to the public ID it looks up.
fn build_reference_public_id(target: &Reference, context: &HostContext) -> String {
    match target {
        Reference::Svc { host, group, name } => build_child_public_id(host, Some(group), name),
        Reference::Ext { host, name } => build_child_public_id(host, None, name),
        Reference::Host { host } => host.clone(),
        Reference::Local { group, name } => {
            let effective_group = group.as_deref().or(context.group.as_deref());
            build_child_public_id(&context.host, effective_group, name)
        }
    }
}

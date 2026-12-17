//! Coordination change rules: touch resolution, effective state and errors.

use otti_api::{ChangeState, NodeId, Timestamp};

use crate::model::Model;

/// Why a coordination change operation did not complete.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ChangeError {
    /// No change has the requested ID.
    #[error("change {id} not found")]
    NotFound {
        /// The ID that matched no change.
        id: String,
    },
    /// A touch text matched no node in the current graph.
    #[error("no node matches the touch {touch:?}")]
    TouchNotFound {
        /// The touch text that matched no node.
        touch: String,
    },
    /// A touch text matched more than one node in the current graph.
    #[error("the touch {touch:?} matches more than one node")]
    TouchAmbiguous {
        /// The touch text that matched several nodes.
        touch: String,
        /// Internal IDs of the matching nodes, sorted.
        candidates: Vec<String>,
    },
    /// The change's blast radius overlaps open changes.
    #[error("the change overlaps {} open changes", conflicts.len())]
    Conflict {
        /// IDs of the overlapping open changes, sorted.
        conflicts: Vec<String>,
    },
    /// The change is closed, abandoned or its lease has expired.
    #[error("change {id} is not open")]
    NotOpen {
        /// The ID of the change that is not open.
        id: String,
    },
    /// The caller neither owns the change nor is an admin.
    #[error("only the owner or an admin may modify change {id}")]
    Forbidden {
        /// The ID of the change the caller may not modify.
        id: String,
    },
    /// The lease length is zero or above the configured maximum.
    #[error("lease_seconds must be between 1 and {max_lease_seconds}")]
    InvalidLease {
        /// Largest lease the configuration allows, in seconds.
        max_lease_seconds: u32,
    },
}

/// Returns the state of a change at `now`: an expired open lease reads as
/// abandoned.
pub fn derive_change_state(
    _state: ChangeState,
    _expires_at: Timestamp,
    _now: Timestamp,
) -> ChangeState {
    todo!()
}

/// Resolves a touch text to exactly one node by public ID, alias or exact
/// internal ID.
pub fn resolve_touch_node(_model: &Model, _touch: &str) -> Result<NodeId, ChangeError> {
    todo!()
}

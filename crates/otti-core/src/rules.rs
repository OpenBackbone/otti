//! Stable rule IDs, default severities and violation construction.
//!
//! The bare enum replaces a `strum` dependency: `as_str`, `ALL_RULES` and
//! serde renames are exhaustive matches here, so adding a rule is one edit.

use otti_api::{NodeId, Severity, Violation};
use serde::{Deserialize, Serialize};

use crate::config::{Config, Level};

pub use crate::constant::ALL_RULES;

/// Every rule Otti can report, with its stable wire ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RuleId {
    /// Two reporters use the same public name.
    #[serde(rename = "node.duplicate_name")]
    NodeDuplicateName,
    /// A heartbeat's `sent_at` differs from server time by more than the
    /// configured skew.
    #[serde(rename = "clock.skew")]
    ClockSkew,
    /// A VM UUID matches more than one host child (or a host child matches
    /// more than one VM reporter).
    #[serde(rename = "identity.conflict")]
    IdentityConflict,
    /// No UUID on either side, but a unique MAC-set match proposes a merge.
    #[serde(rename = "identity.proposed")]
    IdentityProposed,
    /// The reporter's identity is a random persisted ID, not derived from a
    /// machine ID.
    #[serde(rename = "identity.weak")]
    IdentityWeak,
    /// A label under `io.otti.` is not part of the grammar.
    #[serde(rename = "label.unknown_key")]
    LabelUnknownKey,
    /// A label key or value does not match the grammar.
    #[serde(rename = "label.malformed")]
    LabelMalformed,
    /// Two declarations give different notes for the same edge target.
    #[serde(rename = "label.note_conflict")]
    LabelNoteConflict,
    /// A reference is syntactically invalid.
    #[serde(rename = "ref.malformed")]
    RefMalformed,
    /// A reference resolves to no node.
    #[serde(rename = "ref.dangling")]
    RefDangling,
    /// A reference resolves to more than one node.
    #[serde(rename = "ref.ambiguous")]
    RefAmbiguous,
    /// A reference names an unknown kind prefix.
    #[serde(rename = "ref.unknown_kind")]
    RefUnknownKind,
    /// Two nodes declare the same route hostname.
    #[serde(rename = "route.duplicate_host")]
    RouteDuplicateHost,
}

impl RuleId {
    /// The stable wire ID, e.g. `ref.dangling`.
    pub fn as_str(self) -> &'static str {
        todo!()
    }

    /// Default severity when the config does not override the rule.
    ///
    /// `clock.skew`, `identity.proposed` and `identity.weak` are warnings by
    /// specification; identity conflicts, duplicate names and unresolved or
    /// malformed references and labels fail a check. `label.unknown_key` and
    /// `label.note_conflict` are warnings because they do not break edges.
    pub fn default_level(self) -> Level {
        let _ = self;
        todo!()
    }
}

/// Builds a [`Violation`] for `rule` unless the config sets it to
/// [`Level::Off`].
///
/// `node` is the node the violation is about; `key` and `value` carry the
/// offending label when a label caused it; `candidates` lists every candidate
/// for ambiguous references and identities, sorted by the caller.
pub fn violation(
    rule: RuleId,
    node: Option<&NodeId>,
    key: Option<&str>,
    value: Option<&str>,
    candidates: Vec<String>,
    config: &Config,
) -> Option<Violation> {
    let _ = (rule, node, key, value, candidates, config);
    let _: Option<Violation> = None;
    let _: Option<Severity> = None;
    todo!()
}

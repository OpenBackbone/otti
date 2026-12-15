//! Stable rule IDs, default severities and violation construction.

use otti_api::{NodeId, Violation};
use serde::{Deserialize, Serialize};

use crate::config::{Config, Level};
use crate::constant::{
    RULE_CLOCK_SKEW, RULE_IDENTITY_CONFLICT, RULE_IDENTITY_PROPOSED, RULE_IDENTITY_WEAK,
    RULE_LABEL_MALFORMED, RULE_LABEL_NOTE_CONFLICT, RULE_LABEL_UNKNOWN_KEY,
    RULE_NODE_DUPLICATE_NAME, RULE_REF_AMBIGUOUS, RULE_REF_DANGLING, RULE_REF_MALFORMED,
    RULE_REF_UNKNOWN_KIND, RULE_ROUTE_DUPLICATE_HOST,
};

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
    /// A strong identity key matches more than one node on either side.
    #[serde(rename = "identity.conflict")]
    IdentityConflict,
    /// No strong key on either side, but a unique MAC match proposes a merge.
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
    pub fn get_wire_id(self) -> &'static str {
        match self {
            RuleId::NodeDuplicateName => RULE_NODE_DUPLICATE_NAME,
            RuleId::ClockSkew => RULE_CLOCK_SKEW,
            RuleId::IdentityConflict => RULE_IDENTITY_CONFLICT,
            RuleId::IdentityProposed => RULE_IDENTITY_PROPOSED,
            RuleId::IdentityWeak => RULE_IDENTITY_WEAK,
            RuleId::LabelUnknownKey => RULE_LABEL_UNKNOWN_KEY,
            RuleId::LabelMalformed => RULE_LABEL_MALFORMED,
            RuleId::LabelNoteConflict => RULE_LABEL_NOTE_CONFLICT,
            RuleId::RefMalformed => RULE_REF_MALFORMED,
            RuleId::RefDangling => RULE_REF_DANGLING,
            RuleId::RefAmbiguous => RULE_REF_AMBIGUOUS,
            RuleId::RefUnknownKind => RULE_REF_UNKNOWN_KIND,
            RuleId::RouteDuplicateHost => RULE_ROUTE_DUPLICATE_HOST,
        }
    }

    /// Default severity when the config does not override the rule.
    pub fn get_default_level(self) -> Level {
        match self {
            RuleId::ClockSkew
            | RuleId::IdentityProposed
            | RuleId::IdentityWeak
            | RuleId::LabelUnknownKey
            | RuleId::LabelNoteConflict => Level::Warning,
            RuleId::NodeDuplicateName
            | RuleId::IdentityConflict
            | RuleId::LabelMalformed
            | RuleId::RefMalformed
            | RuleId::RefDangling
            | RuleId::RefAmbiguous
            | RuleId::RefUnknownKind
            | RuleId::RouteDuplicateHost => Level::Error,
        }
    }
}

/// Builds a [`Violation`] for `rule` unless the config sets it to
/// [`Level::Off`].
pub fn build_violation(
    rule: RuleId,
    node: Option<&NodeId>,
    key: Option<&str>,
    value: Option<&str>,
    candidates: Vec<String>,
    config: &Config,
) -> Option<Violation> {
    let severity = config.get_level(rule).convert_to_severity()?;
    Some(Violation {
        rule: rule.get_wire_id().to_owned(),
        severity,
        node: node.cloned(),
        key: key.map(str::to_owned),
        value: value.map(str::to_owned),
        candidates,
    })
}

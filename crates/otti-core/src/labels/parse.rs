//! Label parsing into declarations and raw parse-time violations.

use std::collections::BTreeMap;

use otti_api::constant::METADATA_LABEL_PREFIX;

use crate::constant::{
    ALIAS_HYPHEN, ALIAS_MAXIMUM_LENGTH, DEPENDS_ON_LONG_LABEL_PREFIX,
    DEPENDS_ON_SHORTHAND_LABEL_SUFFIX, HOST_KEY_SUFFIX, HOSTNAME_TRAILING_DOT,
    ID_SEGMENT_SEPARATOR, LABEL_LIST_SEPARATOR, LABEL_PREFIX, NOTE_KEY_SUFFIX,
    REFERENCE_KIND_EXTERNAL_PREFIX, REFERENCE_KIND_HOST_PREFIX, REFERENCE_KIND_SERVICE_PREFIX,
    ROUTE_LABEL_PREFIX, TARGET_KEY_SUFFIX, VIA_KEY_SUFFIX,
};
use crate::references::{HostContext, Reference, ReferenceError};
use crate::rules::RuleId;

/// One declaration parsed from an `io.otti.*` label set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declaration {
    /// A dependency declaration: shorthand `io.otti.depends_on` or long form
    /// `io.otti.depends_on.<alias>.target` with an optional `.note`.
    DependsOn {
        /// Alias of the long form; `None` for the shorthand list.
        alias: Option<String>,
        /// Target reference.
        target: Reference,
        /// Free text from `.note`, if present.
        note: Option<String>,
    },
    /// A route declaration: `io.otti.route.<alias>.*`.
    Route {
        /// Alias naming the declaration.
        alias: String,
        /// Validated DNS hostname, with one trailing root dot removed.
        host: String,
        /// Intermediaries the route passes through.
        via: Vec<Reference>,
        /// Free text from `.note`, if present.
        note: Option<String>,
    },
}

/// A label violation found without the node context or config needed to turn
/// it into a [`otti_api::Violation`]. Severity is applied when it is recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawViolation {
    /// Stable rule ID.
    pub rule: RuleId,
    /// The offending label key.
    pub key: String,
    /// The offending label value, when the key has one.
    pub value: Option<String>,
    /// Candidate node IDs or names, when the rule has candidates.
    pub candidates: Vec<String>,
}

/// Parsed labels of one node, ready for resolution.
pub(super) struct LabelEntry {
    pub(super) context: HostContext,
    pub(super) declarations: Vec<Declaration>,
}

/// Parsed meaning of one `io.otti.*` label key.
enum LabelKind<'a> {
    DependsOnShorthand,
    DependsOnTarget(&'a str),
    DependsOnNote(&'a str),
    RouteHost(&'a str),
    RouteVia(&'a str),
    RouteNote(&'a str),
    Metadata,
    Unknown,
}

/// Accumulates declarations and raw violations while parsing a label set.
struct LabelParser<'a> {
    labels: &'a BTreeMap<String, String>,
    declarations: Vec<Declaration>,
    violations: Vec<RawViolation>,
}

/// Parses every `io.otti.*` key in `labels` into declarations and parse-time
/// violations, in deterministic key order. Route hostnames are validated with
/// `hostname_validator::is_valid` after removing one trailing root dot, and
/// resolution violations are left to the graph.
pub fn parse_labels(labels: &BTreeMap<String, String>) -> (Vec<Declaration>, Vec<RawViolation>) {
    let mut parser = LabelParser::new(labels);
    for (key, value) in labels {
        let Some(kind) = classify_label(key) else {
            continue;
        };
        dispatch_label(&mut parser, key, value, kind);
    }
    parser.finish()
}

/// Classifies a label key into its declaration kind and alias, or `None` when
/// the key is not an `io.otti.*` label.
fn classify_label(key: &str) -> Option<LabelKind<'_>> {
    let remainder = key.strip_prefix(LABEL_PREFIX)?;
    if remainder == DEPENDS_ON_SHORTHAND_LABEL_SUFFIX {
        return Some(LabelKind::DependsOnShorthand);
    }
    if let Some(rest) = remainder.strip_prefix(DEPENDS_ON_LONG_LABEL_PREFIX) {
        return Some(classify_depends_on_suffix(rest));
    }
    if let Some(rest) = remainder.strip_prefix(ROUTE_LABEL_PREFIX) {
        return Some(classify_route_suffix(rest));
    }
    if key.starts_with(METADATA_LABEL_PREFIX) {
        return Some(LabelKind::Metadata);
    }
    Some(LabelKind::Unknown)
}

/// Classifies the part of a long-form `depends_on` label after its prefix.
fn classify_depends_on_suffix(rest: &str) -> LabelKind<'_> {
    if let Some(alias) = rest.strip_suffix(TARGET_KEY_SUFFIX) {
        return LabelKind::DependsOnTarget(alias);
    }
    if let Some(alias) = rest.strip_suffix(NOTE_KEY_SUFFIX) {
        return LabelKind::DependsOnNote(alias);
    }
    LabelKind::Unknown
}

/// Classifies the part of a route label after its prefix.
fn classify_route_suffix(rest: &str) -> LabelKind<'_> {
    if let Some(alias) = rest.strip_suffix(HOST_KEY_SUFFIX) {
        return LabelKind::RouteHost(alias);
    }
    if let Some(alias) = rest.strip_suffix(VIA_KEY_SUFFIX) {
        return LabelKind::RouteVia(alias);
    }
    if let Some(alias) = rest.strip_suffix(NOTE_KEY_SUFFIX) {
        return LabelKind::RouteNote(alias);
    }
    LabelKind::Unknown
}

/// Routes one classified label to its parser handler.
fn dispatch_label(parser: &mut LabelParser<'_>, key: &str, value: &str, kind: LabelKind<'_>) {
    match kind {
        LabelKind::DependsOnShorthand => parser.parse_shorthand_depends_on(key, value),
        LabelKind::DependsOnTarget(alias) => {
            if parser.check_alias(key, value, alias) {
                parser.parse_depends_on_target(key, value, alias);
            }
        }
        LabelKind::DependsOnNote(alias) => {
            if parser.check_alias(key, value, alias) {
                parser.check_depends_on_note_key(key, value, alias);
            }
        }
        LabelKind::RouteHost(alias) => {
            if parser.check_alias(key, value, alias) {
                parser.parse_route_host(key, value, alias);
            }
        }
        LabelKind::RouteVia(alias) | LabelKind::RouteNote(alias) => {
            if parser.check_alias(key, value, alias) {
                parser.check_route_auxiliary_key(key, value, alias);
            }
        }
        LabelKind::Metadata => parser.parse_metadata_label(key, value),
        LabelKind::Unknown => parser.report_unknown_key(key, value),
    }
}

impl<'a> LabelParser<'a> {
    /// Creates a parser over one label set.
    fn new(labels: &'a BTreeMap<String, String>) -> Self {
        Self {
            labels,
            declarations: Vec::new(),
            violations: Vec::new(),
        }
    }

    /// Returns the declarations and violations collected so far.
    fn finish(self) -> (Vec<Declaration>, Vec<RawViolation>) {
        (self.declarations, self.violations)
    }

    /// Records a parse-time violation.
    fn report(&mut self, rule: RuleId, key: &str, value: Option<String>) {
        self.violations.push(build_raw_violation(rule, key, value));
    }

    /// Records a malformed label value or key.
    fn report_malformed(&mut self, key: &str, value: &str) {
        self.report(RuleId::LabelMalformed, key, Some(value.to_owned()));
    }

    /// Records an unknown `io.otti.*` label key.
    fn report_unknown_key(&mut self, key: &str, value: &str) {
        self.report(RuleId::LabelUnknownKey, key, Some(value.to_owned()));
    }

    /// Reports a malformed alias and returns whether it is valid.
    fn check_alias(&mut self, key: &str, value: &str, alias: &str) -> bool {
        if is_valid_alias(alias) {
            return true;
        }
        self.report_malformed(key, value);
        false
    }

    /// Parses the comma-separated reference list of the shorthand label.
    fn parse_shorthand_depends_on(&mut self, key: &str, value: &str) {
        let (targets, list_violations) = parse_reference_list(value, key);
        self.violations.extend(list_violations);
        for target in targets {
            self.declarations.push(Declaration::DependsOn {
                alias: None,
                target,
                note: None,
            });
        }
    }

    /// Parses a long-form target label and attaches its note when present.
    fn parse_depends_on_target(&mut self, key: &str, value: &str, alias: &str) {
        let target = match Reference::parse_reference(value) {
            Ok(target) => target,
            Err(error) => {
                self.report(rule_for_reference_error(error), key, Some(value.to_owned()));
                return;
            }
        };
        let note_key = build_depends_on_long_key(alias, NOTE_KEY_SUFFIX);
        let note = self.labels.get(&note_key).cloned();
        self.declarations.push(Declaration::DependsOn {
            alias: Some(alias.to_owned()),
            target,
            note,
        });
    }

    /// Rejects a `.note` key that has no matching `.target` key.
    fn check_depends_on_note_key(&mut self, key: &str, value: &str, alias: &str) {
        let target_key = build_depends_on_long_key(alias, TARGET_KEY_SUFFIX);
        if !self.labels.contains_key(&target_key) {
            self.report_malformed(key, value);
        }
    }

    /// Parses a route host label and its required `.via` list.
    fn parse_route_host(&mut self, key: &str, value: &str, alias: &str) {
        let host = value.strip_suffix(HOSTNAME_TRAILING_DOT).unwrap_or(value);
        if !hostname_validator::is_valid(host) {
            self.report_malformed(key, value);
            return;
        }
        let via_key = build_route_key(alias, VIA_KEY_SUFFIX);
        let Some(via_value) = self.labels.get(&via_key) else {
            self.report_malformed(key, value);
            return;
        };
        let (via, via_violations) = parse_reference_list(via_value, &via_key);
        self.violations.extend(via_violations);
        let note_key = build_route_key(alias, NOTE_KEY_SUFFIX);
        let note = self.labels.get(&note_key).cloned();
        self.declarations.push(Declaration::Route {
            alias: alias.to_owned(),
            host: host.to_owned(),
            via,
            note,
        });
    }

    /// Validates a route `.via` or `.note` key against `.host`.
    fn check_route_auxiliary_key(&mut self, key: &str, value: &str, alias: &str) {
        let host_key = build_route_key(alias, HOST_KEY_SUFFIX);
        if !self.labels.contains_key(&host_key) {
            self.report_malformed(key, value);
        }
    }

    /// Validates an `io.otti.metadata.<key>` label; metadata declarations add no
    /// label edges.
    fn parse_metadata_label(&mut self, key: &str, value: &str) {
        let metadata_key = key.strip_prefix(METADATA_LABEL_PREFIX).unwrap_or_default();
        if !otti_api::is_valid_metadata_key(metadata_key) {
            self.report_malformed(key, value);
        }
    }
}

/// Parses a comma-separated list of references, keeping valid ones.
fn parse_reference_list(raw_list: &str, key: &str) -> (Vec<Reference>, Vec<RawViolation>) {
    let mut references = Vec::new();
    let mut violations = Vec::new();
    for raw_reference in raw_list.split(LABEL_LIST_SEPARATOR) {
        match Reference::parse_reference(raw_reference) {
            Ok(reference) => references.push(reference),
            Err(error) => violations.push(build_raw_violation(
                rule_for_reference_error(error),
                key,
                Some(raw_reference.to_owned()),
            )),
        }
    }
    (references, violations)
}

/// Whether `alias` matches `[a-z][a-z0-9-]{0,30}`.
fn is_valid_alias(alias: &str) -> bool {
    if alias.chars().count() > ALIAS_MAXIMUM_LENGTH {
        return false;
    }
    let mut characters = alias.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    characters.all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == ALIAS_HYPHEN
    })
}

/// Maps a reference parse error to its rule.
fn rule_for_reference_error(error: ReferenceError) -> RuleId {
    match error {
        ReferenceError::Malformed => RuleId::RefMalformed,
        ReferenceError::UnknownKind => RuleId::RefUnknownKind,
    }
}

/// Builds a [`RawViolation`] for one label key.
fn build_raw_violation(rule: RuleId, key: &str, value: Option<String>) -> RawViolation {
    RawViolation {
        rule,
        key: key.to_owned(),
        value,
        candidates: Vec::new(),
    }
}

/// Reconstructs the shorthand `depends_on` label key.
fn build_shorthand_depends_on_key() -> String {
    format!("{LABEL_PREFIX}{DEPENDS_ON_SHORTHAND_LABEL_SUFFIX}")
}

/// Reconstructs a long-form `depends_on` key for `alias`.
fn build_depends_on_long_key(alias: &str, suffix: &str) -> String {
    format!("{LABEL_PREFIX}{DEPENDS_ON_LONG_LABEL_PREFIX}{alias}{suffix}")
}

/// Reconstructs the label key a `depends_on` declaration came from.
pub(super) fn build_depends_on_target_key(alias: &Option<String>) -> String {
    match alias {
        Some(alias) => build_depends_on_long_key(alias, TARGET_KEY_SUFFIX),
        None => build_shorthand_depends_on_key(),
    }
}

/// Reconstructs the note label key of a `depends_on` declaration.
pub(super) fn build_depends_on_note_key(alias: &Option<String>) -> String {
    match alias {
        Some(alias) => build_depends_on_long_key(alias, NOTE_KEY_SUFFIX),
        None => build_shorthand_depends_on_key(),
    }
}

/// Reconstructs a route label key for `alias`.
pub(super) fn build_route_key(alias: &str, suffix: &str) -> String {
    format!("{LABEL_PREFIX}{ROUTE_LABEL_PREFIX}{alias}{suffix}")
}

/// Renders a parsed reference back to its label text.
pub(super) fn build_reference_text(reference: &Reference) -> String {
    match reference {
        Reference::Svc { host, group, name } => format!(
            "{REFERENCE_KIND_SERVICE_PREFIX}{host}{ID_SEGMENT_SEPARATOR}{group}{ID_SEGMENT_SEPARATOR}{name}"
        ),
        Reference::Ext { host, name } => {
            format!("{REFERENCE_KIND_EXTERNAL_PREFIX}{host}{ID_SEGMENT_SEPARATOR}{name}")
        }
        Reference::Host { host } => format!("{REFERENCE_KIND_HOST_PREFIX}{host}"),
        Reference::Local {
            group: Some(group),
            name,
        } => format!("{group}{ID_SEGMENT_SEPARATOR}{name}"),
        Reference::Local { group: None, name } => name.clone(),
    }
}

//! Parsing and application of `io.otti.*` label edges.
//!
//! Only keys starting with [`crate::constant::LABEL_PREFIX`] are read here;
//! other labels are ignored.

use std::collections::{BTreeMap, BTreeSet};

use otti_api::constant::{METADATA_LABEL_PREFIX, NODE_KIND_ROUTE};
use otti_api::{EdgeKind, Node, NodeId, NodeState, Violation};
use petgraph::Direction;
use petgraph::stable_graph::{EdgeIndex, NodeIndex, StableDiGraph};
use petgraph::visit::EdgeRef;

use crate::config::Config;
use crate::constant::{
    ALIAS_HYPHEN, ALIAS_MAXIMUM_LENGTH, DEPENDS_ON_LONG_LABEL_PREFIX,
    DEPENDS_ON_SHORTHAND_LABEL_SUFFIX, HOST_KEY_SUFFIX, HOSTNAME_TRAILING_DOT,
    ID_SEGMENT_SEPARATOR, LABEL_LIST_SEPARATOR, LABEL_PREFIX, NOTE_KEY_SUFFIX,
    REFERENCE_KIND_EXTERNAL_PREFIX, REFERENCE_KIND_HOST_PREFIX, REFERENCE_KIND_SERVICE_PREFIX,
    ROUTE_LABEL_PREFIX, ROUTE_NODE_ID_PREFIX, TARGET_KEY_SUFFIX, VIA_KEY_SUFFIX,
};
use crate::graph::{Build, add_edge_once, insert_node};
use crate::identifiers;
use crate::model::{EdgeWeight, Model};
use crate::references::{HostContext, Reference, ReferenceError, Resolution, resolve_reference};
use crate::rules::{RuleId, build_violation};
use crate::store::{Inputs, StoredReport};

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
/// it into a [`Violation`]. Severity is applied when it is recorded.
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
struct LabelEntry {
    context: HostContext,
    declarations: Vec<Declaration>,
}

/// A declaration whose references have been resolved against a graph.
enum ResolvedDeclaration {
    DependsOn {
        alias: Option<String>,
        target: Option<NodeId>,
        note: Option<String>,
    },
    Route {
        host: String,
        via: Vec<NodeId>,
        note: Option<String>,
    },
}

/// Resolved labels of one node, ready to add edges or report conflicts.
struct ResolvedLabelEntry {
    context: HostContext,
    declarations: Vec<ResolvedDeclaration>,
}

/// One route declaration in the duplicate-host check.
struct RouteDeclarationTableEntry<'a> {
    context: &'a HostContext,
    alias: &'a str,
}

/// Notes declared for one resolved dependency target.
struct TargetNoteState {
    notes: BTreeSet<String>,
    conflicted: bool,
}

/// Parses every `io.otti.*` key in `labels` into declarations and parse-time
/// violations, in deterministic key order. Route hostnames are validated with
/// `hostname_validator::is_valid` after removing one trailing root dot, and
/// resolution violations are left to the graph.
pub fn parse_labels(labels: &BTreeMap<String, String>) -> (Vec<Declaration>, Vec<RawViolation>) {
    let mut declarations = Vec::new();
    let mut violations = Vec::new();
    for (key, value) in labels {
        let Some(remainder) = key.strip_prefix(LABEL_PREFIX) else {
            continue;
        };
        if remainder == DEPENDS_ON_SHORTHAND_LABEL_SUFFIX {
            parse_shorthand_depends_on(key, value, &mut declarations, &mut violations);
            continue;
        }
        if remainder.starts_with(DEPENDS_ON_LONG_LABEL_PREFIX) {
            parse_long_depends_on_label(
                key,
                value,
                remainder,
                labels,
                &mut declarations,
                &mut violations,
            );
            continue;
        }
        if remainder.starts_with(ROUTE_LABEL_PREFIX) {
            parse_route_label(
                key,
                value,
                remainder,
                labels,
                &mut declarations,
                &mut violations,
            );
            continue;
        }
        if key.starts_with(METADATA_LABEL_PREFIX) {
            parse_metadata_label(key, value, &mut violations);
            continue;
        }
        violations.push(build_raw_violation(
            RuleId::LabelUnknownKey,
            key,
            Some(value.clone()),
        ));
    }
    (declarations, violations)
}

/// Checks a candidate label set against `model` without storing anything,
/// reporting parse, resolution, note-conflict and duplicate-route violations
/// with severities from `config`.
pub fn check_labels(
    labels: &BTreeMap<String, String>,
    context: &HostContext,
    model: &Model,
    config: &Config,
) -> Vec<Violation> {
    let mut violations = Vec::new();
    let (declarations, raw_violations) = parse_labels(labels);
    append_raw_violations(
        &raw_violations,
        context.node.as_ref(),
        config,
        &mut violations,
    );
    let entries = build_label_entries(declarations, context);
    emit_route_duplicate_violations(&entries, config, &mut violations);
    emit_model_route_duplicate_violations(&entries, model, config, &mut violations);
    let resolved_entries =
        resolve_label_entries(&entries, model.get_graph(), config, &mut violations);
    for entry in &resolved_entries {
        let _ = collect_depends_on_notes(entry, config, &mut violations);
    }
    violations
}

/// Adds all `io.otti.*` label edges, route nodes and violations to `build`.
///
/// Called once by [`crate::graph::build_model`] after nodes, `Hosts` and
/// `starts_after` `Startup` edges exist. A declared `DependsOn` replaces a
/// `Startup` edge to the same target; unresolved references add no edges and
/// keep only `ref.dangling` or `ref.ambiguous`. Route nodes use internal ID
/// `route:<hostname>`, public ID `<hostname>`, kind `route`, state `Unknown`
/// and no reporter.
pub(crate) fn add_label_edges(inputs: &Inputs, build: &mut Build, config: &Config) {
    let entries = collect_label_entries(inputs, config, &mut build.violations);
    emit_route_duplicate_violations(&entries, config, &mut build.violations);
    let resolved_entries =
        { resolve_label_entries(&entries, &build.graph, config, &mut build.violations) };
    for entry in &resolved_entries {
        let notes = collect_depends_on_notes(entry, config, &mut build.violations);
        add_depends_on_edges(entry, &notes, build);
        add_route_edges(entry, build);
    }
}

/// Collects each node's parsed labels and parse-time violations in report order.
fn collect_label_entries(
    inputs: &Inputs,
    config: &Config,
    violations: &mut Vec<Violation>,
) -> Vec<LabelEntry> {
    let mut reports: Vec<&StoredReport> = inputs.reports.iter().collect();
    reports.sort_by(|left, right| left.reporter.cmp(&right.reporter));
    let mut entries = Vec::new();
    for stored in reports {
        let host_public_id = identifiers::build_subject_public_id(&stored.report.subject.name);
        let subject_context = HostContext {
            node: Some(identifiers::build_node_id(&stored.reporter, None)),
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
            let child_context = HostContext {
                node: Some(identifiers::build_node_id(
                    &stored.reporter,
                    Some(&child.key),
                )),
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
fn build_label_entries(declarations: Vec<Declaration>, context: &HostContext) -> Vec<LabelEntry> {
    if declarations.is_empty() {
        return Vec::new();
    }
    vec![LabelEntry {
        context: context.clone(),
        declarations,
    }]
}

/// Parses the comma-separated reference list of the shorthand label.
fn parse_shorthand_depends_on(
    key: &str,
    value: &str,
    declarations: &mut Vec<Declaration>,
    violations: &mut Vec<RawViolation>,
) {
    let (targets, list_violations) = parse_reference_list(value, key);
    violations.extend(list_violations);
    for target in targets {
        declarations.push(Declaration::DependsOn {
            alias: None,
            target,
            note: None,
        });
    }
}

/// Parses an `io.otti.depends_on.<alias>.*` label key and value.
fn parse_long_depends_on_label(
    key: &str,
    value: &str,
    remainder: &str,
    labels: &BTreeMap<String, String>,
    declarations: &mut Vec<Declaration>,
    violations: &mut Vec<RawViolation>,
) {
    let Some(rest) = remainder.strip_prefix(DEPENDS_ON_LONG_LABEL_PREFIX) else {
        return;
    };
    if let Some(alias) = rest.strip_suffix(TARGET_KEY_SUFFIX) {
        parse_depends_on_target(key, value, alias, labels, declarations, violations);
        return;
    }
    if let Some(alias) = rest.strip_suffix(NOTE_KEY_SUFFIX) {
        check_depends_on_note_key(key, value, alias, labels, violations);
        return;
    }
    violations.push(build_raw_violation(
        RuleId::LabelUnknownKey,
        key,
        Some(value.to_owned()),
    ));
}

/// Parses a long-form target label and attaches its note when present.
fn parse_depends_on_target(
    key: &str,
    value: &str,
    alias: &str,
    labels: &BTreeMap<String, String>,
    declarations: &mut Vec<Declaration>,
    violations: &mut Vec<RawViolation>,
) {
    if !is_valid_alias(alias) {
        violations.push(build_raw_violation(
            RuleId::LabelMalformed,
            key,
            Some(value.to_owned()),
        ));
        return;
    }
    let target = match Reference::parse_reference(value) {
        Ok(target) => target,
        Err(error) => {
            violations.push(build_raw_violation(
                rule_for_reference_error(error),
                key,
                Some(value.to_owned()),
            ));
            return;
        }
    };
    let note_key = build_depends_on_long_key(alias, NOTE_KEY_SUFFIX);
    let note = labels.get(&note_key).cloned();
    declarations.push(Declaration::DependsOn {
        alias: Some(alias.to_owned()),
        target,
        note,
    });
}

/// Rejects a `.note` key that has no matching `.target` key.
fn check_depends_on_note_key(
    key: &str,
    value: &str,
    alias: &str,
    labels: &BTreeMap<String, String>,
    violations: &mut Vec<RawViolation>,
) {
    if !is_valid_alias(alias) {
        violations.push(build_raw_violation(
            RuleId::LabelMalformed,
            key,
            Some(value.to_owned()),
        ));
        return;
    }
    let target_key = build_depends_on_long_key(alias, TARGET_KEY_SUFFIX);
    if !labels.contains_key(&target_key) {
        violations.push(build_raw_violation(
            RuleId::LabelMalformed,
            key,
            Some(value.to_owned()),
        ));
    }
}

/// Parses an `io.otti.route.<alias>.*` label key and value.
fn parse_route_label(
    key: &str,
    value: &str,
    remainder: &str,
    labels: &BTreeMap<String, String>,
    declarations: &mut Vec<Declaration>,
    violations: &mut Vec<RawViolation>,
) {
    let Some(rest) = remainder.strip_prefix(ROUTE_LABEL_PREFIX) else {
        return;
    };
    if let Some(alias) = rest.strip_suffix(HOST_KEY_SUFFIX) {
        parse_route_host(key, value, alias, labels, declarations, violations);
        return;
    }
    if let Some(alias) = rest.strip_suffix(VIA_KEY_SUFFIX) {
        check_route_auxiliary_key(key, value, alias, labels, violations);
        return;
    }
    if let Some(alias) = rest.strip_suffix(NOTE_KEY_SUFFIX) {
        check_route_auxiliary_key(key, value, alias, labels, violations);
        return;
    }
    violations.push(build_raw_violation(
        RuleId::LabelUnknownKey,
        key,
        Some(value.to_owned()),
    ));
}

/// Parses a route host label and its required `.via` list.
fn parse_route_host(
    key: &str,
    value: &str,
    alias: &str,
    labels: &BTreeMap<String, String>,
    declarations: &mut Vec<Declaration>,
    violations: &mut Vec<RawViolation>,
) {
    if !is_valid_alias(alias) {
        violations.push(build_raw_violation(
            RuleId::LabelMalformed,
            key,
            Some(value.to_owned()),
        ));
        return;
    }
    let host = value.strip_suffix(HOSTNAME_TRAILING_DOT).unwrap_or(value);
    if !hostname_validator::is_valid(host) {
        violations.push(build_raw_violation(
            RuleId::LabelMalformed,
            key,
            Some(value.to_owned()),
        ));
        return;
    }
    let via_key = build_route_key(alias, VIA_KEY_SUFFIX);
    let Some(via_value) = labels.get(&via_key) else {
        violations.push(build_raw_violation(
            RuleId::LabelMalformed,
            key,
            Some(value.to_owned()),
        ));
        return;
    };
    let (via, via_violations) = parse_reference_list(via_value, &via_key);
    violations.extend(via_violations);
    let note_key = build_route_key(alias, NOTE_KEY_SUFFIX);
    let note = labels.get(&note_key).cloned();
    declarations.push(Declaration::Route {
        alias: alias.to_owned(),
        host: host.to_owned(),
        via,
        note,
    });
}

/// Validates a route `.via` or `.note` key against alias syntax and `.host`.
fn check_route_auxiliary_key(
    key: &str,
    value: &str,
    alias: &str,
    labels: &BTreeMap<String, String>,
    violations: &mut Vec<RawViolation>,
) {
    if !is_valid_alias(alias) {
        violations.push(build_raw_violation(
            RuleId::LabelMalformed,
            key,
            Some(value.to_owned()),
        ));
        return;
    }
    let host_key = build_route_key(alias, HOST_KEY_SUFFIX);
    if !labels.contains_key(&host_key) {
        violations.push(build_raw_violation(
            RuleId::LabelMalformed,
            key,
            Some(value.to_owned()),
        ));
    }
}

/// Validates an `io.otti.metadata.<key>` label; metadata declarations add no
/// label edges.
fn parse_metadata_label(key: &str, value: &str, violations: &mut Vec<RawViolation>) {
    let metadata_key = key.strip_prefix(METADATA_LABEL_PREFIX).unwrap_or_default();
    if !otti_api::is_valid_metadata_key(metadata_key) {
        violations.push(build_raw_violation(
            RuleId::LabelMalformed,
            key,
            Some(value.to_owned()),
        ));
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
fn build_depends_on_target_key(alias: &Option<String>) -> String {
    match alias {
        Some(alias) => build_depends_on_long_key(alias, TARGET_KEY_SUFFIX),
        None => build_shorthand_depends_on_key(),
    }
}

/// Reconstructs the note label key of a `depends_on` declaration.
fn build_depends_on_note_key(alias: &Option<String>) -> String {
    match alias {
        Some(alias) => build_depends_on_long_key(alias, NOTE_KEY_SUFFIX),
        None => build_shorthand_depends_on_key(),
    }
}

/// Reconstructs a route label key for `alias`.
fn build_route_key(alias: &str, suffix: &str) -> String {
    format!("{LABEL_PREFIX}{ROUTE_LABEL_PREFIX}{alias}{suffix}")
}

/// Renders a parsed reference back to its label text.
fn build_reference_text(reference: &Reference) -> String {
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

/// Turns parse-time raw violations into configured violations.
fn append_raw_violations(
    raw_violations: &[RawViolation],
    node: Option<&NodeId>,
    config: &Config,
    violations: &mut Vec<Violation>,
) {
    for raw_violation in raw_violations {
        violations.extend(build_violation(
            raw_violation.rule,
            node,
            Some(&raw_violation.key),
            raw_violation.value.as_deref(),
            raw_violation.candidates.clone(),
            config,
        ));
    }
}

/// Resolves every declaration in `entries` and records unresolved references.
fn resolve_label_entries(
    entries: &[LabelEntry],
    graph: &StableDiGraph<Node, EdgeWeight>,
    config: &Config,
    violations: &mut Vec<Violation>,
) -> Vec<ResolvedLabelEntry> {
    let mut resolved_entries = Vec::new();
    for entry in entries {
        let mut declarations = Vec::new();
        for declaration in &entry.declarations {
            declarations.push(resolve_declaration(
                declaration,
                &entry.context,
                graph,
                config,
                violations,
            ));
        }
        resolved_entries.push(ResolvedLabelEntry {
            context: entry.context.clone(),
            declarations,
        });
    }
    resolved_entries
}

/// Resolves one declaration's references and records failures.
fn resolve_declaration(
    declaration: &Declaration,
    context: &HostContext,
    graph: &StableDiGraph<Node, EdgeWeight>,
    config: &Config,
    violations: &mut Vec<Violation>,
) -> ResolvedDeclaration {
    match declaration {
        Declaration::DependsOn {
            alias,
            target,
            note,
        } => {
            let key = build_depends_on_target_key(alias);
            let resolved_target =
                resolve_and_record(target, context, &key, graph, config, violations);
            ResolvedDeclaration::DependsOn {
                alias: alias.clone(),
                target: resolved_target,
                note: note.clone(),
            }
        }
        Declaration::Route {
            alias,
            host,
            via,
            note,
        } => {
            let key = build_route_key(alias, VIA_KEY_SUFFIX);
            let mut resolved_via = Vec::new();
            for reference in via {
                if let Some(target_id) =
                    resolve_and_record(reference, context, &key, graph, config, violations)
                {
                    resolved_via.push(target_id);
                }
            }
            ResolvedDeclaration::Route {
                host: host.clone(),
                via: resolved_via,
                note: note.clone(),
            }
        }
    }
}

/// Resolves a reference, returning its node or recording dangling/ambiguous.
fn resolve_and_record(
    reference: &Reference,
    context: &HostContext,
    key: &str,
    graph: &StableDiGraph<Node, EdgeWeight>,
    config: &Config,
    violations: &mut Vec<Violation>,
) -> Option<NodeId> {
    let resolution = resolve_reference(reference, context, graph);
    let reference_text = build_reference_text(reference);
    match resolution {
        Resolution::Resolved(node_id) => Some(node_id),
        Resolution::Dangling => {
            violations.extend(build_violation(
                RuleId::RefDangling,
                context.node.as_ref(),
                Some(key),
                Some(&reference_text),
                Vec::new(),
                config,
            ));
            None
        }
        Resolution::Ambiguous(candidates) => {
            let candidate_ids: Vec<String> = candidates
                .iter()
                .map(|candidate| candidate.0.clone())
                .collect();
            violations.extend(build_violation(
                RuleId::RefAmbiguous,
                context.node.as_ref(),
                Some(key),
                Some(&reference_text),
                candidate_ids,
                config,
            ));
            None
        }
    }
}

/// Reports a route hostname declared more than once in `entries`.
fn emit_route_duplicate_violations(
    entries: &[LabelEntry],
    config: &Config,
    violations: &mut Vec<Violation>,
) {
    let mut declarations_by_host: BTreeMap<&str, Vec<RouteDeclarationTableEntry<'_>>> =
        BTreeMap::new();
    for entry in entries {
        for declaration in &entry.declarations {
            let Declaration::Route { alias, host, .. } = declaration else {
                continue;
            };
            declarations_by_host.entry(host.as_str()).or_default().push(
                RouteDeclarationTableEntry {
                    context: &entry.context,
                    alias: alias.as_str(),
                },
            );
        }
    }
    for (host, declarations) in &declarations_by_host {
        if declarations.len() <= 1 {
            continue;
        }
        for (index, declaration) in declarations.iter().enumerate() {
            let key = build_route_key(declaration.alias, HOST_KEY_SUFFIX);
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
            violations.extend(build_violation(
                RuleId::RouteDuplicateHost,
                declaration.context.node.as_ref(),
                Some(&key),
                Some(host),
                candidates,
                config,
            ));
        }
    }
}

/// Reports candidate route hosts already declared by another node in `model`.
fn emit_model_route_duplicate_violations(
    entries: &[LabelEntry],
    model: &Model,
    config: &Config,
    violations: &mut Vec<Violation>,
) {
    for entry in entries {
        for declaration in &entry.declarations {
            let Declaration::Route { alias, host, .. } = declaration else {
                continue;
            };
            let candidates = collect_existing_route_owners(model, host, &entry.context);
            if candidates.is_empty() {
                continue;
            }
            let key = build_route_key(alias, HOST_KEY_SUFFIX);
            violations.extend(build_violation(
                RuleId::RouteDuplicateHost,
                entry.context.node.as_ref(),
                Some(&key),
                Some(host),
                candidates,
                config,
            ));
        }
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
fn collect_depends_on_notes(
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

/// Adds the resolved `DependsOn` edges of one node.
fn add_depends_on_edges(
    entry: &ResolvedLabelEntry,
    notes: &BTreeMap<NodeId, Option<String>>,
    build: &mut Build,
) {
    let Some(owner_id) = entry.context.node.as_ref() else {
        return;
    };
    let Some(owner_index) = build.by_id.get(owner_id).copied() else {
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
fn add_route_edges(entry: &ResolvedLabelEntry, build: &mut Build) {
    let Some(owner_id) = entry.context.node.as_ref() else {
        return;
    };
    let Some(owner_index) = build.by_id.get(owner_id).copied() else {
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
            owner_index,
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

//! Reference resolution and raw-to-configured violation conversion.

use otti_api::{Node, NodeId, Violation};
use petgraph::stable_graph::StableDiGraph;

use crate::config::Config;
use crate::constant::VIA_KEY_SUFFIX;
use crate::model::EdgeWeight;
use crate::references::{HostContext, Reference, Resolution, resolve_reference};
use crate::rules::{RuleId, build_violation};

use super::parse::{
    Declaration, LabelEntry, RawViolation, build_depends_on_target_key, build_reference_text,
    build_route_key,
};

/// A declaration whose references have been resolved against a graph.
pub(super) enum ResolvedDeclaration {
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
pub(super) struct ResolvedLabelEntry {
    pub(super) context: HostContext,
    pub(super) declarations: Vec<ResolvedDeclaration>,
}

/// Turns parse-time raw violations into configured violations.
pub(super) fn append_raw_violations(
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
pub(super) fn resolve_label_entries(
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

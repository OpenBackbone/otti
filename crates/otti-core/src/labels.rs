//! Parsing, checking and application of `io.otti.*` label edges.
//!
//! The private submodules follow the stages: parsing labels, resolving
//! references against a graph and adding edges to a build.

mod edges;
mod parse;
mod resolve;

use std::collections::BTreeMap;

use otti_api::Violation;

use crate::config::Config;
use crate::graph::Build;
use crate::model::Model;
use crate::references::HostContext;
use crate::store::Inputs;

use edges::{
    add_depends_on_edges, add_route_edges, build_label_entries, collect_depends_on_notes,
    collect_label_entries, emit_model_route_duplicate_violations, emit_route_duplicate_violations,
};
pub use parse::{Declaration, RawViolation, parse_labels};
use resolve::{append_raw_violations, resolve_label_entries};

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
    let entries = collect_label_entries(
        inputs,
        config,
        &build.merged_children,
        &mut build.violations,
    );
    emit_route_duplicate_violations(&entries, config, &mut build.violations);
    let resolved_entries =
        { resolve_label_entries(&entries, &build.graph, config, &mut build.violations) };
    for entry in &resolved_entries {
        let notes = collect_depends_on_notes(entry, config, &mut build.violations);
        add_depends_on_edges(entry, &notes, build);
        add_route_edges(entry, build);
    }
}

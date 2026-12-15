//! Parsing and application of `io.otti.*` label edges.
//!
//! Only keys starting with [`crate::constant::LABEL_PREFIX`] are read here;
//! other labels are ignored.

use std::collections::BTreeMap;

use otti_api::Violation;

use crate::config::Config;
use crate::graph::Build;
use crate::model::Model;
use crate::references::{HostContext, Reference};
use crate::rules::RuleId;
use crate::store::Inputs;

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

/// Parses every `io.otti.*` key in `labels` into declarations and parse-time
/// violations, in deterministic key order. Route hostnames are validated with
/// `hostname_validator::is_valid` after removing one trailing root dot, and
/// resolution violations are left to the graph.
pub fn parse_labels(labels: &BTreeMap<String, String>) -> (Vec<Declaration>, Vec<RawViolation>) {
    let _ = hostname_validator::is_valid;
    let _ = labels;
    todo!()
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
    let _ = (labels, context, model, config);
    todo!()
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
    let _ = (inputs, build, config);
    todo!()
}

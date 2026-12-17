//! Formatting of command output.

use otti_api::{Impact, NodeLookup, TokenCreateResponse};

use crate::error::CliError;

/// Formats a value as pretty JSON with a trailing newline.
pub fn format_pretty_json<Value: serde::Serialize>(value: &Value) -> Result<String, CliError> {
    let _ = value;
    todo!()
}

/// Formats a node lookup as pretty JSON or human-readable node lines.
pub fn format_node_lookup(lookup: &NodeLookup, json: bool) -> Result<String, CliError> {
    let _ = (lookup, json);
    todo!()
}

/// Formats an impact result as pretty JSON or human-readable affected paths.
pub fn format_impact(impact: &Impact, json: bool) -> Result<String, CliError> {
    let _ = (impact, json);
    todo!()
}

/// Formats a created join token as pretty JSON or a single token line.
pub fn format_join_token(response: &TokenCreateResponse, json: bool) -> Result<String, CliError> {
    let _ = (response, json);
    todo!()
}

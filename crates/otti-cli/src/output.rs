//! Formatting of command output.

use std::io::Write;

use otti_api::{EdgeKind, Impact, ImpactEntry, Node, NodeLookup, TokenCreateResponse};

use crate::constant::{
    LINE_TERMINATOR, OUTPUT_EDGE_DEPENDS_ON, OUTPUT_EDGE_HOSTS, OUTPUT_EDGE_ROUTE_DESTINATION,
    OUTPUT_EDGE_ROUTE_VIA, OUTPUT_EDGE_STARTUP, OUTPUT_FIELD_SEPARATOR, OUTPUT_PATH_SEPARATOR,
    OUTPUT_STEP_SEPARATOR,
};
use crate::error::CliError;

/// Formats a value as pretty JSON with a trailing newline.
pub fn format_pretty_json<Value: serde::Serialize>(value: &Value) -> Result<String, CliError> {
    let mut text = serde_json::to_string_pretty(value).map_err(convert_to_output_error)?;
    text.push_str(LINE_TERMINATOR);
    Ok(text)
}

/// Formats a node lookup as pretty JSON or human-readable node lines.
pub fn format_node_lookup(lookup: &NodeLookup, json: bool) -> Result<String, CliError> {
    if json {
        return format_pretty_json(lookup);
    }
    let lines: Vec<String> = lookup.nodes.iter().map(format_node_line).collect();
    Ok(join_output_lines(&lines))
}

/// Formats an impact result as pretty JSON or human-readable affected paths.
pub fn format_impact(impact: &Impact, json: bool) -> Result<String, CliError> {
    if json {
        return format_pretty_json(impact);
    }
    let lines: Vec<String> = impact.entries.iter().map(format_impact_entry).collect();
    Ok(join_output_lines(&lines))
}

/// Formats a created join token as pretty JSON or a single token line.
pub fn format_join_token(response: &TokenCreateResponse, json: bool) -> Result<String, CliError> {
    if json {
        return format_pretty_json(response);
    }
    Ok([response.token.as_str(), LINE_TERMINATOR].concat())
}

fn convert_to_output_error(error: serde_json::Error) -> CliError {
    CliError::Io(std::io::Error::other(error))
}

/// Writes formatted command output to the caller's stream.
pub(crate) fn write_output(output: &mut dyn Write, text: &str) -> Result<(), CliError> {
    output.write_all(text.as_bytes())?;
    Ok(())
}

/// Joins output lines into one text block ending in a line terminator.
pub(crate) fn join_output_lines(lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let mut text = lines.join(LINE_TERMINATOR);
    text.push_str(LINE_TERMINATOR);
    text
}

fn format_node_line(node: &Node) -> String {
    [
        node.public_id.as_str(),
        OUTPUT_FIELD_SEPARATOR,
        node.kind.as_str(),
        OUTPUT_FIELD_SEPARATOR,
        node.id.0.as_str(),
    ]
    .concat()
}

pub(crate) fn format_impact_entry(entry: &ImpactEntry) -> String {
    let mut line = entry.node.0.clone();
    for step in &entry.path {
        line.push_str(OUTPUT_PATH_SEPARATOR);
        line.push_str(format_edge_kind(step.edge));
        line.push_str(OUTPUT_STEP_SEPARATOR);
        line.push_str(&step.node.0);
    }
    line
}

fn format_edge_kind(edge_kind: EdgeKind) -> &'static str {
    match edge_kind {
        EdgeKind::Hosts => OUTPUT_EDGE_HOSTS,
        EdgeKind::DependsOn => OUTPUT_EDGE_DEPENDS_ON,
        EdgeKind::Startup => OUTPUT_EDGE_STARTUP,
        EdgeKind::RouteDestination => OUTPUT_EDGE_ROUTE_DESTINATION,
        EdgeKind::RouteVia => OUTPUT_EDGE_ROUTE_VIA,
    }
}

//! Subcommand handlers.

use std::io::Write;

use otti_api::JoinTokenCreateRequest;

use crate::agentless::{run_enroll, run_refresh};
use crate::api::ApiClient;
use crate::change::run_change;
use crate::check::run_check;
use crate::cli::{CommandLine, CommandLineCommand, ImpactOptions, JoinTokenOptions, WhereOptions};
use crate::config::{CliConfig, load_token, resolve_config};
use crate::error::CliError;
use crate::output::{format_impact, format_join_token, format_node_lookup, format_pretty_json};

/// Runs the parsed command line and writes command output to `output`.
pub fn run_command_line(command_line: CommandLine, output: &mut dyn Write) -> Result<(), CliError> {
    let config = resolve_config(&command_line)?;
    let client = ApiClient::new(config.server_url.clone())?;
    match &command_line.command {
        CommandLineCommand::Where(options) => run_where(options, &config, &client, output),
        CommandLineCommand::Impact(options) => run_impact(options, &config, &client, output),
        CommandLineCommand::Graph => run_graph(&config, &client, output),
        CommandLineCommand::JoinToken(options) => run_join_token(options, &config, &client, output),
        CommandLineCommand::Enroll(options) => run_enroll(options, &config, &client, output),
        CommandLineCommand::Refresh(options) => run_refresh(options, &config, &client, output),
        CommandLineCommand::Check(options) => run_check(options, &config, &client, output),
        CommandLineCommand::Change(options) => run_change(options, &config, &client, output),
    }
}

/// Runs the `where` subcommand and writes matching nodes to `output`.
pub fn run_where(
    options: &WhereOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let token = load_token(&config.token_file)?;
    let lookup = client.lookup_nodes(&token, &options.query)?;
    if lookup.nodes.is_empty() {
        return Err(CliError::NoMatch {
            query: options.query.clone(),
        });
    }
    let text = format_node_lookup(&lookup, options.json)?;
    write_output(output, &text)
}

/// Runs the `impact` subcommand and writes affected nodes to `output`.
pub fn run_impact(
    options: &ImpactOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let token = load_token(&config.token_file)?;
    let impact = client.compute_impact(&token, &options.root)?;
    let text = format_impact(&impact, options.json)?;
    write_output(output, &text)
}

/// Runs the `graph` subcommand and writes pretty API JSON to `output`.
pub fn run_graph(
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let token = load_token(&config.token_file)?;
    let graph = client.get_graph(&token)?;
    let text = format_pretty_json(&graph)?;
    write_output(output, &text)
}

/// Runs the `join-token` subcommand and writes the created token to `output`.
pub fn run_join_token(
    options: &JoinTokenOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let token = load_token(&config.token_file)?;
    let request = JoinTokenCreateRequest {
        ttl_seconds: options.ttl_seconds,
    };
    let response = client.create_join_token(&token, &request)?;
    let text = format_join_token(&response, options.json)?;
    write_output(output, &text)
}

fn write_output(output: &mut dyn Write, text: &str) -> Result<(), CliError> {
    output.write_all(text.as_bytes())?;
    Ok(())
}

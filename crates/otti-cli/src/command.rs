//! Subcommand handlers.

use std::io::Write;

use otti_api::JoinTokenCreateRequest;

use crate::agentless::{run_enroll, run_refresh};
use crate::api::ApiClient;
use crate::change::run_change;
use crate::check::run_check;
use crate::cli::{
    CommandLine, CommandLineCommand, GraphOptions, ImpactOptions, JoinTokenOptions, WhereOptions,
};
use crate::config::{CliConfig, get_process_environment_variable, load_token, resolve_config};
use crate::connect::run_connect;
use crate::constant::USAGE_CONNECT_REJECTS_SERVER_FLAG_MESSAGE;
use crate::discover::run_discover;
use crate::error::CliError;
use crate::metadata_filter::{MetadataFilter, format_metadata_filters, parse_metadata_filters};
use crate::output::{format_impact, format_join_token, format_node_lookup, format_pretty_json};

/// Runs the parsed command line and writes command output to `output`.
pub fn run_command_line(command_line: CommandLine, output: &mut dyn Write) -> Result<(), CliError> {
    match &command_line.command {
        CommandLineCommand::Discover(options) => run_discover(options, output),
        CommandLineCommand::Connect(options) => {
            if command_line.server.is_some() {
                return Err(CliError::Usage(
                    USAGE_CONNECT_REJECTS_SERVER_FLAG_MESSAGE.to_owned(),
                ));
            }
            let current_directory = std::env::current_dir()?;
            run_connect(
                options,
                command_line.token_file.as_deref(),
                &get_process_environment_variable,
                &current_directory,
                output,
            )
        }
        _ => run_server_command_line(&command_line, output),
    }
}

fn run_server_command_line(
    command_line: &CommandLine,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let config = resolve_config(command_line)?;
    let client = ApiClient::new(config.server_url.clone());
    match &command_line.command {
        CommandLineCommand::Where(options) => run_where(options, &config, &client, output),
        CommandLineCommand::Impact(options) => run_impact(options, &config, &client, output),
        CommandLineCommand::Graph(options) => run_graph(options, &config, &client, output),
        CommandLineCommand::JoinToken(options) => run_join_token(options, &config, &client, output),
        CommandLineCommand::Enroll(options) => run_enroll(options, &config, &client, output),
        CommandLineCommand::Refresh(options) => run_refresh(options, &config, &client, output),
        CommandLineCommand::Check(options) => run_check(options, &config, &client, output),
        CommandLineCommand::Change(options) => run_change(options, &config, &client, output),
        CommandLineCommand::Discover(_) => {
            unreachable!("discover runs without server configuration")
        }
        CommandLineCommand::Connect(_) => {
            unreachable!("connect runs without server configuration")
        }
    }
}

/// Runs the `where` subcommand and writes matching nodes to `output`.
pub fn run_where(
    options: &WhereOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let metadata_filters = parse_metadata_filters(&options.metadata)?;
    let token = load_token(&config.token_file)?;
    let lookup = client.lookup_nodes(&token, options.query.as_deref(), &metadata_filters)?;
    if lookup.nodes.is_empty() {
        return Err(build_no_match_error(
            options.query.as_deref(),
            &metadata_filters,
        ));
    }
    let text = format_node_lookup(&lookup, options.json)?;
    write_output(output, &text)
}

/// Builds the no-match error for the query, metadata filters or both.
fn build_no_match_error(query: Option<&str>, metadata_filters: &[MetadataFilter]) -> CliError {
    match query {
        Some(query) if metadata_filters.is_empty() => CliError::NoMatch {
            query: query.to_owned(),
        },
        Some(query) => CliError::NoMatchQueryAndMetadata {
            query: query.to_owned(),
            filters: format_metadata_filters(metadata_filters),
        },
        None => CliError::NoMatchMetadata {
            filters: format_metadata_filters(metadata_filters),
        },
    }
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
    options: &GraphOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let metadata_filters = parse_metadata_filters(&options.metadata)?;
    let token = load_token(&config.token_file)?;
    let graph = client.get_graph(&token, &metadata_filters)?;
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

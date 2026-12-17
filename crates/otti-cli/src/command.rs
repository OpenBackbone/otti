//! Subcommand handlers.

use std::io::Write;

use crate::api::ApiClient;
use crate::cli::{CommandLine, ImpactOptions, JoinTokenOptions, WhereOptions};
use crate::config::CliConfig;
use crate::error::CliError;

/// Runs the parsed command line and writes command output to `output`.
pub fn run_command_line(command_line: CommandLine, output: &mut dyn Write) -> Result<(), CliError> {
    let _ = (command_line, output);
    todo!()
}

/// Runs the `where` subcommand and writes matching nodes to `output`.
pub fn run_where(
    options: &WhereOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let _ = (options, config, client, output);
    todo!()
}

/// Runs the `impact` subcommand and writes affected nodes to `output`.
pub fn run_impact(
    options: &ImpactOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let _ = (options, config, client, output);
    todo!()
}

/// Runs the `graph` subcommand and writes pretty API JSON to `output`.
pub fn run_graph(
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let _ = (config, client, output);
    todo!()
}

/// Runs the `join-token` subcommand and writes the created token to `output`.
pub fn run_join_token(
    options: &JoinTokenOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let _ = (options, config, client, output);
    todo!()
}

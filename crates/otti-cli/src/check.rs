//! Label check subcommand: candidate label loading, execution and formatting.

use std::collections::BTreeMap;
use std::io::Write;

use otti_api::LabelCheckResponse;

use crate::api::ApiClient;
use crate::cli::CheckOptions;
use crate::config::CliConfig;
use crate::error::{CliError, CommandExitCode};

/// Parses one `key=value` label argument.
pub fn parse_label_argument(argument: &str) -> Result<(String, String), CliError> {
    let _ = argument;
    todo!()
}

/// Parses a flat YAML or JSON map of candidate labels.
pub fn parse_labels_map(text: &str) -> Result<BTreeMap<String, String>, CliError> {
    let _ = text;
    todo!()
}

/// Loads candidate labels from the `--labels` file or stdin and `--label`
/// arguments, with later arguments overriding earlier keys.
pub fn load_candidate_labels(options: &CheckOptions) -> Result<BTreeMap<String, String>, CliError> {
    let _ = options;
    todo!()
}

/// Formats a label check response as pretty JSON or human-readable violations.
pub fn format_label_check(response: &LabelCheckResponse, json: bool) -> Result<String, CliError> {
    let _ = (response, json);
    todo!()
}

/// Maps a label check response to the CLI exit code outcome.
pub fn get_check_exit_code(response: &LabelCheckResponse) -> CommandExitCode {
    let _ = response;
    todo!()
}

/// Runs the `check` subcommand and writes formatted violations to `output`.
pub fn run_check(
    options: &CheckOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let _ = (options, config, client, output);
    todo!()
}

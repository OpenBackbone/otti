//! Label check subcommand: candidate label loading, execution and formatting.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use otti_api::{LabelCheckRequest, LabelCheckResponse, Severity, Violation};

use crate::api::ApiClient;
use crate::cli::CheckOptions;
use crate::config::{CliConfig, load_token};
use crate::constant::{
    LABEL_ARGUMENT_SEPARATOR, LINE_TERMINATOR, OUTPUT_FIELD_SEPARATOR, OUTPUT_SEVERITY_ERROR,
    OUTPUT_SEVERITY_WARNING, PROBLEM_CANDIDATE_SEPARATOR, STANDARD_INPUT_PATH,
    USAGE_INVALID_LABEL_ARGUMENT_PREFIX, USAGE_INVALID_LABELS_MAP_PREFIX,
    USAGE_MISSING_LABELS_INPUT,
};
use crate::error::{CliError, CommandExitCode};
use crate::output::format_pretty_json;

/// Parses one `key=value` label argument.
pub fn parse_label_argument(argument: &str) -> Result<(String, String), CliError> {
    let Some((key, value)) = argument.split_once(LABEL_ARGUMENT_SEPARATOR) else {
        return Err(CliError::Usage(build_invalid_label_argument_message(
            argument,
        )));
    };
    if key.is_empty() {
        return Err(CliError::Usage(build_invalid_label_argument_message(
            argument,
        )));
    }
    Ok((key.to_owned(), value.to_owned()))
}

/// Parses a flat YAML or JSON map of candidate labels.
pub fn parse_labels_map(text: &str) -> Result<BTreeMap<String, String>, CliError> {
    otti_api::parse_yaml::<BTreeMap<String, String>>(text)
        .map_err(|error| CliError::Usage(build_invalid_labels_map_message(&error.to_string())))
}

/// Loads candidate labels from the `--labels` file or stdin and `--label`
/// arguments, with later arguments overriding earlier keys.
pub fn load_candidate_labels(options: &CheckOptions) -> Result<BTreeMap<String, String>, CliError> {
    if options.labels.is_none() && options.label.is_empty() {
        return Err(CliError::Usage(USAGE_MISSING_LABELS_INPUT.to_owned()));
    }
    let mut labels = load_labels_file_option(options.labels.as_deref())?;
    for argument in &options.label {
        let (key, value) = parse_label_argument(argument)?;
        labels.insert(key, value);
    }
    Ok(labels)
}

/// Formats a label check response as pretty JSON or human-readable violations.
pub fn format_label_check(response: &LabelCheckResponse, json: bool) -> Result<String, CliError> {
    if json {
        return format_pretty_json(response);
    }
    let lines: Vec<String> = response.violations.iter().map(format_violation).collect();
    Ok(join_violation_lines(&lines))
}

/// Maps a label check response to the CLI exit code outcome.
pub fn get_check_exit_code(response: &LabelCheckResponse) -> CommandExitCode {
    if response
        .violations
        .iter()
        .any(|violation| violation.severity == Severity::Error)
    {
        return CommandExitCode::Domain;
    }
    CommandExitCode::Success
}

/// Runs the `check` subcommand and writes formatted violations to `output`.
pub fn run_check(
    options: &CheckOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let labels = load_candidate_labels(options)?;
    let token = load_token(&config.token_file)?;
    let request = LabelCheckRequest {
        labels,
        host: options.host.clone(),
        group: options.group.clone(),
    };
    let response = client.check_labels(&token, &request)?;
    let text = format_label_check(&response, options.json)?;
    output.write_all(text.as_bytes())?;
    if get_check_exit_code(&response) == CommandExitCode::Domain {
        return Err(CliError::CheckFailed);
    }
    Ok(())
}

fn build_invalid_label_argument_message(argument: &str) -> String {
    [USAGE_INVALID_LABEL_ARGUMENT_PREFIX, argument].concat()
}

fn build_invalid_labels_map_message(error_text: &str) -> String {
    [USAGE_INVALID_LABELS_MAP_PREFIX, error_text].concat()
}

fn load_labels_file_option(path: Option<&Path>) -> Result<BTreeMap<String, String>, CliError> {
    let Some(path) = path else {
        return Ok(BTreeMap::new());
    };
    let text = read_labels_file_text(path)?;
    parse_labels_map(&text)
}

fn read_labels_file_text(path: &Path) -> Result<String, CliError> {
    if path == Path::new(STANDARD_INPUT_PATH) {
        return read_standard_input().map_err(|source| build_labels_file_error(path, source));
    }
    std::fs::read_to_string(path).map_err(|source| build_labels_file_error(path, source))
}

fn read_standard_input() -> std::io::Result<String> {
    std::io::read_to_string(std::io::stdin().lock())
}

fn build_labels_file_error(path: &Path, source: std::io::Error) -> CliError {
    CliError::LabelsFile {
        path: path.to_path_buf(),
        source,
    }
}

fn format_violation(violation: &Violation) -> String {
    let mut fields = vec![
        format_severity(violation.severity).to_owned(),
        violation.rule.clone(),
    ];
    append_optional_field(
        &mut fields,
        violation.node.as_ref().map(|node| node.0.as_str()),
    );
    append_optional_field(&mut fields, violation.key.as_deref());
    append_optional_field(&mut fields, violation.value.as_deref());
    if !violation.candidates.is_empty() {
        fields.push(violation.candidates.join(PROBLEM_CANDIDATE_SEPARATOR));
    }
    fields.join(OUTPUT_FIELD_SEPARATOR)
}

fn append_optional_field(fields: &mut Vec<String>, value: Option<&str>) {
    if let Some(value) = value {
        fields.push(value.to_owned());
    }
}

fn format_severity(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => OUTPUT_SEVERITY_ERROR,
        Severity::Warning => OUTPUT_SEVERITY_WARNING,
    }
}

fn join_violation_lines(lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let mut text = lines.join(LINE_TERMINATOR);
    text.push_str(LINE_TERMINATOR);
    text
}

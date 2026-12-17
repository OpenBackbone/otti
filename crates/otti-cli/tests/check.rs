//! Label check parsing, label loading, formatting and API client.

mod common;

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use clap::Parser;
use common::constant::*;
use common::fake_server::ScriptedHttpServer;
use common::write_test_token_file;
use otti_api::constant::{AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_SEPARATOR, CHECK_PATH};
use otti_api::{LabelCheckRequest, LabelCheckResponse};
use otti_cli::api::ApiClient;
use otti_cli::check::{
    format_label_check, get_check_exit_code, load_candidate_labels, parse_label_argument,
    parse_labels_map, run_check,
};
use otti_cli::cli::{CheckOptions, CommandLine, CommandLineCommand};
use otti_cli::config::CliConfig;
use otti_cli::constant::{
    AUTHORIZATION_HEADER_NAME, CLI_PROGRAM_NAME, EXIT_CODE_DOMAIN, LABEL_ARGUMENT_SEPARATOR,
    STANDARD_INPUT_PATH,
};
use otti_cli::error::{CliError, CommandExitCode};

fn build_label_argument(key: &str, value: &str) -> String {
    format!("{key}{LABEL_ARGUMENT_SEPARATOR}{value}")
}

fn build_expected_flat_labels() -> BTreeMap<String, String> {
    BTreeMap::from([
        (
            TEST_LABEL_DEPENDS_ON_KEY.to_owned(),
            TEST_LABEL_DEPENDS_ON_VALUE.to_owned(),
        ),
        (
            TEST_LABEL_ROUTE_HOST_KEY.to_owned(),
            TEST_LABEL_ROUTE_HOST_VALUE.to_owned(),
        ),
    ])
}

fn build_check_options(labels: Option<PathBuf>, label: Vec<String>, json: bool) -> CheckOptions {
    CheckOptions {
        host: TEST_NODE_PUBLIC_ID.to_owned(),
        group: Some(TEST_CHECK_GROUP.to_owned()),
        labels,
        label,
        json,
    }
}

fn parse_check_response(fixture: &str) -> LabelCheckResponse {
    serde_json::from_str(fixture).expect("label check response fixture")
}

fn write_labels_fixture(directory: &Path, file_name: &str, content: &str) -> PathBuf {
    let path = directory.join(file_name);
    std::fs::write(&path, content).expect("write labels file");
    path
}

fn build_test_label_check_request() -> LabelCheckRequest {
    LabelCheckRequest {
        labels: build_expected_flat_labels(),
        host: TEST_NODE_PUBLIC_ID.to_owned(),
        group: Some(TEST_CHECK_GROUP.to_owned()),
    }
}

fn assert_bearer_authorization(request: &str) {
    let expected = [
        AUTHORIZATION_HEADER_NAME,
        HTTP_HEADER_NAME_VALUE_SEPARATOR,
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        TEST_ADMIN_TOKEN,
    ]
    .concat();
    assert!(
        request.contains(&expected),
        "request must carry bearer token"
    );
}

fn parse_request_body(raw_request: &str) -> &str {
    let terminator =
        std::str::from_utf8(HTTP_HEADER_TERMINATOR).expect("header terminator is UTF-8");
    raw_request
        .split_once(terminator)
        .map(|(_, body)| body)
        .expect("request has body")
}

fn run_scripted_check(
    response: &[u8],
    options: CheckOptions,
) -> (Result<(), CliError>, String, Vec<String>) {
    let server = ScriptedHttpServer::start(vec![response.to_vec()]);
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = write_test_token_file(temp_dir.path());
    let server_url = server.get_url();
    let config = CliConfig {
        server_url: server_url.clone(),
        token_file: token_path,
        state_dir: temp_dir.path().to_path_buf(),
    };
    let client = ApiClient::new(server_url).expect("build client");
    let mut output = Vec::new();
    let result = run_check(&options, &config, &client, &mut output);
    let text = String::from_utf8(output).expect("command output is UTF-8");
    let requests = server.get_requests();
    (result, text, requests)
}

fn build_check_command_line(arguments: &[&str]) -> CommandLine {
    CommandLine::try_parse_from(arguments).expect("parse check command")
}

#[test]
fn check_parses_host_group_labels_label_arguments_and_json() {
    let label_argument =
        build_label_argument(TEST_LABEL_DEPENDS_ON_KEY, TEST_LABEL_DEPENDS_ON_VALUE);
    let command_line = build_check_command_line(&[
        CLI_PROGRAM_NAME,
        CLI_CHECK_COMMAND,
        CLI_HOST_FLAG,
        TEST_NODE_PUBLIC_ID,
        CLI_GROUP_FLAG,
        TEST_CHECK_GROUP,
        CLI_LABELS_FLAG,
        CHECK_LABELS_FILE_NAME,
        CLI_LABEL_FLAG,
        label_argument.as_str(),
        CLI_JSON_FLAG,
    ]);
    let CommandLineCommand::Check(options) = command_line.command else {
        panic!("expected check subcommand");
    };
    assert_eq!(options.host, TEST_NODE_PUBLIC_ID);
    assert_eq!(options.group.as_deref(), Some(TEST_CHECK_GROUP));
    assert_eq!(options.labels, Some(PathBuf::from(CHECK_LABELS_FILE_NAME)));
    assert_eq!(options.label, vec![label_argument]);
    assert!(options.json);
}

#[test]
fn check_defaults_group_labels_and_human_output() {
    let command_line = build_check_command_line(&[
        CLI_PROGRAM_NAME,
        CLI_CHECK_COMMAND,
        CLI_HOST_FLAG,
        TEST_NODE_PUBLIC_ID,
    ]);
    let CommandLineCommand::Check(options) = command_line.command else {
        panic!("expected check subcommand");
    };
    assert_eq!(options.host, TEST_NODE_PUBLIC_ID);
    assert_eq!(options.group, None);
    assert_eq!(options.labels, None);
    assert!(options.label.is_empty());
    assert!(!options.json);
}

#[test]
fn check_requires_host() {
    let result = CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_CHECK_COMMAND]);
    assert!(result.is_err());
}

#[test]
fn check_keeps_repeated_label_arguments_in_order() {
    let first = build_label_argument(TEST_LABEL_DEPENDS_ON_KEY, TEST_LABEL_DEPENDS_ON_VALUE);
    let second = build_label_argument(TEST_LABEL_ROUTE_HOST_KEY, TEST_LABEL_ROUTE_HOST_VALUE);
    let command_line = build_check_command_line(&[
        CLI_PROGRAM_NAME,
        CLI_CHECK_COMMAND,
        CLI_HOST_FLAG,
        TEST_NODE_PUBLIC_ID,
        CLI_LABEL_FLAG,
        first.as_str(),
        CLI_LABEL_FLAG,
        second.as_str(),
    ]);
    let CommandLineCommand::Check(options) = command_line.command else {
        panic!("expected check subcommand");
    };
    assert_eq!(options.label, vec![first, second]);
}

#[test]
fn parse_label_argument_splits_key_and_value() {
    let argument = build_label_argument(TEST_LABEL_DEPENDS_ON_KEY, TEST_LABEL_DEPENDS_ON_VALUE);
    let (key, value) = parse_label_argument(&argument).expect("label argument");
    assert_eq!(key, TEST_LABEL_DEPENDS_ON_KEY);
    assert_eq!(value, TEST_LABEL_DEPENDS_ON_VALUE);
}

#[test]
fn parse_label_argument_rejects_missing_separator() {
    let error = parse_label_argument(TEST_LABEL_DEPENDS_ON_KEY).expect_err("missing separator");
    assert!(matches!(error, CliError::Usage(_)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn parse_label_argument_rejects_empty_key() {
    let argument = format!("{LABEL_ARGUMENT_SEPARATOR}{TEST_LABEL_DEPENDS_ON_VALUE}");
    let error = parse_label_argument(&argument).expect_err("empty key");
    assert!(matches!(error, CliError::Usage(_)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn parse_labels_map_reads_yaml_and_json_maps() {
    let expected = build_expected_flat_labels();
    let yaml_map = parse_labels_map(CHECK_LABELS_FLAT_YAML).expect("YAML labels map");
    let json_map = parse_labels_map(CHECK_LABELS_FLAT_JSON).expect("JSON labels map");
    assert_eq!(yaml_map, expected);
    assert_eq!(json_map, expected);
}

#[test]
fn parse_labels_map_rejects_non_map_yaml() {
    let error = parse_labels_map(CHECK_LABELS_NOT_A_MAP_YAML).expect_err("non-map labels YAML");
    assert!(matches!(error, CliError::Usage(_)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn parse_labels_map_rejects_malformed_yaml() {
    let error = parse_labels_map(CHECK_LABELS_MALFORMED_YAML).expect_err("malformed labels YAML");
    assert!(matches!(error, CliError::Usage(_)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn load_candidate_labels_merges_file_and_overrides_with_label_arguments() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let labels_path = write_labels_fixture(
        temp_dir.path(),
        CHECK_LABELS_FILE_NAME,
        CHECK_LABELS_FLAT_YAML,
    );
    let options = build_check_options(
        Some(labels_path),
        vec![
            build_label_argument(TEST_LABEL_DEPENDS_ON_KEY, TEST_LABEL_OVERRIDE_VALUE),
            build_label_argument(
                TEST_LABEL_ROUTE_API_HOST_KEY,
                TEST_LABEL_ROUTE_API_HOST_VALUE,
            ),
        ],
        false,
    );
    let labels = load_candidate_labels(&options).expect("candidate labels");
    assert_eq!(
        labels.get(TEST_LABEL_DEPENDS_ON_KEY).map(String::as_str),
        Some(TEST_LABEL_OVERRIDE_VALUE)
    );
    assert_eq!(
        labels.get(TEST_LABEL_ROUTE_HOST_KEY).map(String::as_str),
        Some(TEST_LABEL_ROUTE_HOST_VALUE)
    );
    assert_eq!(
        labels
            .get(TEST_LABEL_ROUTE_API_HOST_KEY)
            .map(String::as_str),
        Some(TEST_LABEL_ROUTE_API_HOST_VALUE)
    );
    assert_eq!(labels.len(), 3);
}

#[test]
fn load_candidate_labels_accepts_label_arguments_without_file() {
    let options = build_check_options(
        None,
        vec![build_label_argument(
            TEST_LABEL_DEPENDS_ON_KEY,
            TEST_LABEL_DEPENDS_ON_VALUE,
        )],
        false,
    );
    let labels = load_candidate_labels(&options).expect("candidate labels");
    assert_eq!(labels, build_expected_flat_labels_with_depends_on_only());
}

fn build_expected_flat_labels_with_depends_on_only() -> BTreeMap<String, String> {
    BTreeMap::from([(
        TEST_LABEL_DEPENDS_ON_KEY.to_owned(),
        TEST_LABEL_DEPENDS_ON_VALUE.to_owned(),
    )])
}

#[test]
fn load_candidate_labels_rejects_missing_labels_input() {
    let options = build_check_options(None, Vec::new(), false);
    let error = load_candidate_labels(&options).expect_err("missing labels input");
    assert!(matches!(error, CliError::Usage(_)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn load_candidate_labels_rejects_non_map_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let labels_path = write_labels_fixture(
        temp_dir.path(),
        CHECK_LABELS_NOT_A_MAP_FILE_NAME,
        CHECK_LABELS_NOT_A_MAP_YAML,
    );
    let options = build_check_options(Some(labels_path), Vec::new(), false);
    let error = load_candidate_labels(&options).expect_err("non-map labels file");
    assert!(matches!(error, CliError::Usage(_)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn load_candidate_labels_rejects_malformed_labels_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let labels_path = write_labels_fixture(
        temp_dir.path(),
        CHECK_LABELS_MALFORMED_FILE_NAME,
        CHECK_LABELS_MALFORMED_YAML,
    );
    let options = build_check_options(Some(labels_path), Vec::new(), false);
    let error = load_candidate_labels(&options).expect_err("malformed labels file");
    assert!(matches!(error, CliError::Usage(_)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn load_candidate_labels_reports_missing_labels_file_path() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let labels_path = temp_dir.path().join(CHECK_LABELS_MISSING_FILE_NAME);
    let options = build_check_options(Some(labels_path.clone()), Vec::new(), false);
    let error = load_candidate_labels(&options).expect_err("missing labels file");
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
    assert!(error.to_string().contains(CHECK_LABELS_MISSING_FILE_NAME));
    assert!(matches!(
        &error,
        CliError::LabelsFile { path, .. } if path == &labels_path
    ));
}

#[test]
fn format_label_check_json_prints_response() {
    let response = parse_check_response(CHECK_RESPONSE_ERRORS_JSON);
    let output = format_label_check(&response, true).expect("format JSON");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(CHECK_RESPONSE_ERRORS_JSON).expect("response fixture");
    assert_eq!(actual, expected);
}

#[test]
fn format_label_check_human_lists_violations() {
    let response = parse_check_response(CHECK_RESPONSE_ERRORS_JSON);
    let output = format_label_check(&response, false).expect("format human output");
    assert!(output.contains(TEST_RULE_REF_DANGLING));
    assert!(output.contains(TEST_LABEL_DEPENDS_ON_KEY));
    assert!(output.contains(TEST_LABEL_DANGLING_VALUE));
}

#[test]
fn format_label_check_clean_human_output_is_empty() {
    let response = parse_check_response(CHECK_RESPONSE_CLEAN_JSON);
    let output = format_label_check(&response, false).expect("format clean output");
    assert!(output.trim().is_empty());
}

#[test]
fn get_check_exit_code_returns_success_for_clean_response() {
    let response = parse_check_response(CHECK_RESPONSE_CLEAN_JSON);
    assert_eq!(get_check_exit_code(&response), CommandExitCode::Success);
}

#[test]
fn get_check_exit_code_returns_success_for_warnings() {
    let response = parse_check_response(CHECK_RESPONSE_WARNINGS_JSON);
    assert_eq!(get_check_exit_code(&response), CommandExitCode::Success);
}

#[test]
fn get_check_exit_code_returns_domain_for_errors() {
    let response = parse_check_response(CHECK_RESPONSE_ERRORS_JSON);
    assert_eq!(get_check_exit_code(&response), CommandExitCode::Domain);
}

#[test]
fn api_client_check_labels_posts_request_and_parses_response() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHECK_OK_ERRORS_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url()).expect("build client");
    let request = build_test_label_check_request();
    let response = client
        .check_labels(TEST_ADMIN_TOKEN, &request)
        .expect("check labels");
    let expected = parse_check_response(CHECK_RESPONSE_ERRORS_JSON);
    assert_eq!(response, expected);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let raw_request = &requests[0];
    assert!(raw_request.starts_with(HTTP_POST_METHOD_PREFIX));
    assert!(raw_request.contains(CHECK_PATH));
    assert_bearer_authorization(raw_request);
    let actual_request: LabelCheckRequest =
        serde_json::from_str(parse_request_body(raw_request)).expect("label check request JSON");
    assert_eq!(actual_request, request);
}

#[test]
fn run_check_json_prints_api_response() {
    let options = build_check_options(
        None,
        vec![build_label_argument(
            TEST_LABEL_DEPENDS_ON_KEY,
            TEST_LABEL_DEPENDS_ON_VALUE,
        )],
        true,
    );
    let (result, output, requests) = run_scripted_check(HTTP_CHECK_OK_WARNINGS_RESPONSE, options);
    result.expect("check command");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(CHECK_RESPONSE_WARNINGS_JSON).expect("response fixture");
    assert_eq!(actual, expected);
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(CHECK_PATH));
}

#[test]
fn run_check_human_lists_warning_violations() {
    let options = build_check_options(
        None,
        vec![build_label_argument(
            TEST_LABEL_DEPENDS_ON_KEY,
            TEST_LABEL_DEPENDS_ON_VALUE,
        )],
        false,
    );
    let (result, output, _requests) = run_scripted_check(HTTP_CHECK_OK_WARNINGS_RESPONSE, options);
    result.expect("check command with warning");
    assert!(output.contains(TEST_RULE_LABEL_UNKNOWN_KEY));
    assert!(output.contains(TEST_LABEL_UNKNOWN_KEY));
    assert!(output.contains(TEST_LABEL_UNKNOWN_VALUE));
}

#[test]
fn run_check_clean_response_succeeds() {
    let options = build_check_options(
        None,
        vec![build_label_argument(
            TEST_LABEL_DEPENDS_ON_KEY,
            TEST_LABEL_DEPENDS_ON_VALUE,
        )],
        false,
    );
    let (result, output, _requests) = run_scripted_check(HTTP_CHECK_OK_CLEAN_RESPONSE, options);
    result.expect("clean check command");
    assert!(output.trim().is_empty());
}

#[test]
fn run_check_error_violation_returns_failure() {
    let options = build_check_options(
        None,
        vec![build_label_argument(
            TEST_LABEL_DEPENDS_ON_KEY,
            TEST_LABEL_DANGLING_VALUE,
        )],
        false,
    );
    let (result, output, requests) = run_scripted_check(HTTP_CHECK_OK_ERRORS_RESPONSE, options);
    let error = result.expect_err("error-severity violation");
    assert!(matches!(error, CliError::CheckFailed));
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
    assert!(output.contains(TEST_RULE_REF_DANGLING));
    assert!(output.contains(TEST_LABEL_DEPENDS_ON_KEY));
    assert!(output.contains(TEST_LABEL_DANGLING_VALUE));
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(CHECK_PATH));
}

#[test]
fn check_binary_reads_stdin_labels_and_exits_one_without_stderr() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHECK_OK_ERRORS_RESPONSE.to_vec()]);
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = write_test_token_file(temp_dir.path());
    let server_url = server.get_url().to_string();
    let token_file = token_path.to_string_lossy().into_owned();
    let mut child = Command::new(env!("CARGO_BIN_EXE_otti"))
        .args([
            CLI_SERVER_FLAG,
            server_url.as_str(),
            CLI_TOKEN_FILE_FLAG,
            token_file.as_str(),
            CLI_CHECK_COMMAND,
            CLI_HOST_FLAG,
            TEST_NODE_PUBLIC_ID,
            CLI_LABELS_FLAG,
            STANDARD_INPUT_PATH,
            CLI_JSON_FLAG,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn otti");
    let mut stdin = child.stdin.take().expect("child stdin");
    stdin
        .write_all(CHECK_LABELS_FLAT_YAML.as_bytes())
        .expect("write stdin labels");
    drop(stdin);
    let output = child.wait_with_output().expect("wait for otti");
    assert_eq!(output.status.code(), Some(i32::from(EXIT_CODE_DOMAIN)));
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    let actual: serde_json::Value = serde_json::from_str(&stdout).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(CHECK_RESPONSE_ERRORS_JSON).expect("response fixture");
    assert_eq!(actual, expected);
    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].starts_with(HTTP_POST_METHOD_PREFIX));
    assert!(requests[0].contains(CHECK_PATH));
    let actual_request: LabelCheckRequest =
        serde_json::from_str(parse_request_body(&requests[0])).expect("label check request JSON");
    assert_eq!(
        actual_request,
        LabelCheckRequest {
            labels: build_expected_flat_labels(),
            host: TEST_NODE_PUBLIC_ID.to_owned(),
            group: None,
        }
    );
}

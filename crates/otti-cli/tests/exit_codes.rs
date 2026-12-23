//! Process exit code mapping.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::constant::*;
use otti_api::Problem;
use otti_cli::agentless::AgentlessError;
use otti_cli::api::ApiError;
use otti_cli::config::TokenError;
use otti_cli::constant::{
    ENV_CONFIG_FILE, ENV_SERVER_URL, ENV_STATE_DIR, ENV_TOKEN_FILE, EXIT_CODE_DOMAIN,
    EXIT_CODE_FAILURE, EXIT_CODE_SUCCESS, MISSING_CONNECTION_MESSAGE,
};
use otti_cli::error::{CliError, CommandExitCode};
use otti_test_support::constant::{PROBLEM_UNAUTHORIZED_JSON, SYNTHETIC_SERVER_URL};

fn run_otti_binary(arguments: &[&str], config_directory: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_otti"))
        .args(arguments)
        .env(ENV_XDG_CONFIG_HOME, config_directory)
        .env(ENV_HOME, config_directory)
        .env_remove(ENV_SERVER_URL)
        .env_remove(ENV_TOKEN_FILE)
        .env_remove(ENV_CONFIG_FILE)
        .env_remove(ENV_STATE_DIR)
        .output()
        .expect("run otti")
}

#[test]
fn exit_code_numbers_match_contract() {
    assert_eq!(CommandExitCode::Success.get_code(), EXIT_CODE_SUCCESS);
    assert_eq!(CommandExitCode::Domain.get_code(), EXIT_CODE_DOMAIN);
    assert_eq!(CommandExitCode::Failure.get_code(), EXIT_CODE_FAILURE);
}

#[test]
fn no_match_error_has_domain_exit_code() {
    let error = CliError::NoMatch {
        query: TEST_QUERY.to_owned(),
    };
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
}

#[test]
fn no_match_metadata_error_has_domain_exit_code() {
    let error = CliError::NoMatchMetadata {
        filters: TEST_METADATA_ARGUMENT.to_owned(),
    };
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
}

#[test]
fn no_match_query_and_metadata_error_has_domain_exit_code() {
    let error = CliError::NoMatchQueryAndMetadata {
        query: TEST_QUERY.to_owned(),
        filters: TEST_METADATA_ARGUMENT.to_owned(),
    };
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
}

#[test]
fn token_error_has_failure_exit_code() {
    let error = CliError::Token(TokenError::Missing {
        path: PathBuf::from(MISSING_TOKEN_FILE_NAME),
    });
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn missing_connection_binary_exits_with_failure_code() {
    let config_directory = tempfile::tempdir().expect("temp dir");
    let output = run_otti_binary(&[CLI_GRAPH_COMMAND], config_directory.path());
    assert_eq!(output.status.code(), Some(i32::from(EXIT_CODE_FAILURE)));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains(MISSING_CONNECTION_MESSAGE));
}

#[test]
fn refresh_without_token_file_gets_past_config_resolution() {
    let config_directory = tempfile::tempdir().expect("temp dir");
    let missing_inventory_path = config_directory.path().join(TEST_INVENTORY_FILE_NAME);
    let missing_inventory_text = missing_inventory_path.to_string_lossy().into_owned();
    let arguments = [
        CLI_SERVER_FLAG,
        SYNTHETIC_SERVER_URL,
        CLI_REFRESH_COMMAND,
        CLI_ALL_FLAG,
        CLI_INVENTORY_FLAG,
        missing_inventory_text.as_str(),
    ];
    let output = run_otti_binary(&arguments, config_directory.path());
    assert_eq!(output.status.code(), Some(i32::from(EXIT_CODE_FAILURE)));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(!stderr.contains(MISSING_CONNECTION_MESSAGE));
    assert!(stderr.contains(&missing_inventory_text));
}

#[test]
fn impact_problem_has_domain_exit_code() {
    let problem: Problem =
        serde_json::from_str(PROBLEM_IMPACT_AMBIGUOUS_JSON).expect("problem fixture");
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
}

#[test]
fn impact_not_found_problem_has_domain_exit_code() {
    let problem: Problem =
        serde_json::from_str(PROBLEM_IMPACT_NOT_FOUND_JSON).expect("problem fixture");
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
}

#[test]
fn unauthorized_problem_has_failure_exit_code() {
    let problem: Problem =
        serde_json::from_str(PROBLEM_UNAUTHORIZED_JSON).expect("problem fixture");
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn refresh_failed_error_has_failure_exit_code() {
    let error = CliError::RefreshFailed { failed: 1 };
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn invalid_refresh_selection_error_has_failure_exit_code() {
    let error = CliError::InvalidRefreshSelection;
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn timestamp_format_error_has_failure_exit_code() {
    let error = CliError::TimestampFormat(TEST_TIMESTAMP_FORMAT_ERROR.to_owned());
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn discover_failed_error_has_domain_exit_code() {
    let error = CliError::DiscoverFailed;
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
}

#[test]
fn agentless_error_has_failure_exit_code() {
    let error = CliError::Agentless(AgentlessError::DeviceNotFound {
        name: TEST_NODE_PUBLIC_ID.to_owned(),
        path: PathBuf::from(MISSING_TOKEN_FILE_NAME),
    });
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

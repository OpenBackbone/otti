//! Process exit code mapping.

mod common;

use std::path::PathBuf;

use common::constant::*;
use otti_api::Problem;
use otti_cli::agentless::AgentlessError;
use otti_cli::api::ApiError;
use otti_cli::config::{ConfigError, TokenError};
use otti_cli::constant::{EXIT_CODE_DOMAIN, EXIT_CODE_FAILURE, EXIT_CODE_SUCCESS};
use otti_cli::error::{CliError, CommandExitCode};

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
fn missing_connection_error_has_failure_exit_code() {
    let error = CliError::Config(ConfigError::MissingConnection);
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
    assert_eq!(error.get_exit_code().get_code(), EXIT_CODE_FAILURE);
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

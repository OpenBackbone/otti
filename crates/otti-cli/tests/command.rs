//! Command handlers against a scripted HTTP server.

mod common;

use common::constant::*;
use common::{parse_test_command_line, write_test_token_file};
use otti_api::constant::{
    GRAPH_PATH, IMPACT_PATH, JOIN_TOKENS_PATH, NODES_PATH, PROBLEM_CODE_IMPACT_ROOT_AMBIGUOUS,
    PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND, PROBLEM_CODE_INTERNAL, PROBLEM_CODE_UNAUTHORIZED,
};
use otti_cli::api::{ApiError, ProblemClass, classify_problem};
use otti_cli::cli::CommandLine;
use otti_cli::command::run_command_line;
use otti_cli::config::TokenError;
use otti_cli::constant::{
    HTTP_STATUS_CONFLICT, HTTP_STATUS_NOT_FOUND, KEY_VALUE_SEPARATOR, LINE_TERMINATOR,
    NO_MATCH_METADATA_MESSAGE_PREFIX, NO_MATCH_QUERY_AND_METADATA_SEPARATOR,
    NO_MATCH_QUERY_MESSAGE_PREFIX, OUTPUT_EDGE_DEPENDS_ON, OUTPUT_PATH_SEPARATOR,
    OUTPUT_STEP_SEPARATOR,
};
use otti_cli::error::{CliError, CommandExitCode};
use otti_shared::constant::HTTP_STATUS_UNAUTHORIZED;
use otti_test_support::ScriptedHttpServer;
use otti_test_support::constant::{HTTP_STATUS_INTERNAL_SERVER_ERROR, HTTP_UNAUTHORIZED_RESPONSE};

fn run_test_command(command_line: CommandLine) -> (Result<(), CliError>, String) {
    let mut output = Vec::new();
    let result = run_command_line(command_line, &mut output);
    let text = String::from_utf8(output).expect("command output is UTF-8");
    (result, text)
}

fn run_scripted_command(
    response: &[u8],
    trailing_arguments: &[&str],
) -> (Result<(), CliError>, String, Vec<String>) {
    let server = ScriptedHttpServer::start(vec![response.to_vec()]);
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = write_test_token_file(temp_dir.path());
    let server_url = server.get_url().to_string();
    let command_line = parse_test_command_line(&server_url, &token_path, trailing_arguments);
    let (result, output) = run_test_command(command_line);
    let requests = server.get_requests();
    (result, output, requests)
}

#[test]
fn where_json_prints_nodes() {
    let (result, output, requests) = run_scripted_command(
        HTTP_NODE_LOOKUP_OK_RESPONSE,
        &[CLI_WHERE_COMMAND, TEST_QUERY, CLI_JSON_FLAG],
    );
    result.expect("where command");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(NODE_LOOKUP_JSON).expect("node lookup fixture");
    assert_eq!(actual, expected);
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(NODES_PATH));
}

#[test]
fn where_human_output_names_matching_node() {
    let (result, output, _requests) = run_scripted_command(
        HTTP_NODE_LOOKUP_OK_RESPONSE,
        &[CLI_WHERE_COMMAND, TEST_QUERY],
    );
    result.expect("where command");
    assert!(output.contains(TEST_NODE_PUBLIC_ID));
}

#[test]
fn where_without_matches_returns_no_match() {
    let (result, _output, _requests) = run_scripted_command(
        HTTP_NODE_LOOKUP_EMPTY_RESPONSE,
        &[CLI_WHERE_COMMAND, TEST_QUERY],
    );
    let error = result.expect_err("no matching node");
    assert!(matches!(error, CliError::NoMatch { query } if query == TEST_QUERY));
}

#[test]
fn where_metadata_without_matches_returns_no_match_metadata() {
    let (result, _output, requests) = run_scripted_command(
        HTTP_NODE_LOOKUP_EMPTY_RESPONSE,
        &[CLI_WHERE_COMMAND, CLI_METADATA_FLAG, TEST_METADATA_ARGUMENT],
    );
    let error = result.expect_err("no matching metadata node");
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
    let expected_filters = [TEST_METADATA_KEY, KEY_VALUE_SEPARATOR, TEST_METADATA_VALUE].concat();
    assert!(
        matches!(&error, CliError::NoMatchMetadata { filters } if filters == &expected_filters),
        "unexpected error: {error}"
    );
    assert_eq!(
        error.to_string(),
        [NO_MATCH_METADATA_MESSAGE_PREFIX, expected_filters.as_str()].concat()
    );
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(NODES_PATH));
    assert!(requests[0].contains(ENCODED_METADATA_FILTER));
}

#[test]
fn where_query_and_metadata_without_matches_names_both() {
    let (result, _output, requests) = run_scripted_command(
        HTTP_NODE_LOOKUP_EMPTY_RESPONSE,
        &[
            CLI_WHERE_COMMAND,
            TEST_QUERY,
            CLI_METADATA_FLAG,
            TEST_METADATA_ARGUMENT,
        ],
    );
    let error = result.expect_err("no matching query and metadata node");
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
    let expected_filters = [TEST_METADATA_KEY, KEY_VALUE_SEPARATOR, TEST_METADATA_VALUE].concat();
    assert!(
        matches!(
            &error,
            CliError::NoMatchQueryAndMetadata { query, filters }
                if query == TEST_QUERY && filters == &expected_filters
        ),
        "unexpected error: {error}"
    );
    assert_eq!(
        error.to_string(),
        format!(
            "{}{:?}{}{}",
            NO_MATCH_QUERY_MESSAGE_PREFIX,
            TEST_QUERY,
            NO_MATCH_QUERY_AND_METADATA_SEPARATOR,
            expected_filters
        )
    );
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(NODES_PATH));
    assert!(requests[0].contains(ENCODED_METADATA_FILTER));
}

#[test]
fn where_metadata_encodes_filters_and_returns_metadata_json() {
    let (result, output, requests) = run_scripted_command(
        HTTP_NODE_LOOKUP_OK_RESPONSE,
        &[
            CLI_WHERE_COMMAND,
            CLI_METADATA_FLAG,
            TEST_METADATA_ARGUMENT,
            CLI_JSON_FLAG,
        ],
    );
    result.expect("where metadata command");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(NODE_LOOKUP_JSON).expect("node lookup fixture");
    assert_eq!(actual, expected);
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(NODES_PATH));
    assert!(requests[0].contains(ENCODED_METADATA_FILTER));
}

#[test]
fn graph_metadata_encodes_filters() {
    let (result, output, requests) = run_scripted_command(
        HTTP_GRAPH_OK_RESPONSE,
        &[
            CLI_GRAPH_COMMAND,
            CLI_METADATA_FLAG,
            TEST_GRAPH_METADATA_ARGUMENT,
        ],
    );
    result.expect("graph metadata command");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value = serde_json::from_str(GRAPH_JSON).expect("graph fixture");
    assert_eq!(actual, expected);
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(GRAPH_PATH));
    assert!(requests[0].contains(ENCODED_GRAPH_METADATA_FILTER));
}

#[test]
fn invalid_metadata_filters_are_usage_errors_before_api_requests() {
    let invalid_graph_arguments: [&[&str]; 5] = [
        &[TEST_METADATA_KEY],
        &[EMPTY_KEY_METADATA_ARGUMENT],
        &[EMPTY_VALUE_METADATA_ARGUMENT],
        &[TEST_METADATA_ARGUMENT, TEST_METADATA_ARGUMENT],
        &[WHITESPACE_KEY_METADATA_ARGUMENT],
    ];
    for metadata_arguments in invalid_graph_arguments {
        let mut trailing_arguments = vec![CLI_GRAPH_COMMAND];
        for argument in metadata_arguments {
            trailing_arguments.push(CLI_METADATA_FLAG);
            trailing_arguments.push(argument);
        }
        let (result, _output, requests) =
            run_scripted_command(HTTP_GRAPH_OK_RESPONSE, &trailing_arguments);
        let error = result.expect_err("invalid metadata filter");
        assert!(
            matches!(error, CliError::Usage(_)),
            "{metadata_arguments:?}"
        );
        assert!(requests.is_empty(), "{metadata_arguments:?}");
    }
}

#[test]
fn graph_prints_pretty_graph_json() {
    let (result, output, requests) =
        run_scripted_command(HTTP_GRAPH_OK_RESPONSE, &[CLI_GRAPH_COMMAND]);
    result.expect("graph command");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value = serde_json::from_str(GRAPH_JSON).expect("graph fixture");
    assert_eq!(actual, expected);
    assert!(output.lines().count() > 1);
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(GRAPH_PATH));
}

#[test]
fn impact_json_prints_affected_nodes() {
    let (result, output, requests) = run_scripted_command(
        HTTP_IMPACT_OK_RESPONSE,
        &[CLI_IMPACT_COMMAND, TEST_ROOT, CLI_JSON_FLAG],
    );
    result.expect("impact command");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value = serde_json::from_str(IMPACT_JSON).expect("impact fixture");
    assert_eq!(actual, expected);
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(IMPACT_PATH));
    assert!(requests[0].contains(ENCODED_ROOT_VALUE));
}

#[test]
fn join_token_json_prints_created_token() {
    let ttl_seconds = TEST_TTL_SECONDS.to_string();
    let (result, output, requests) = run_scripted_command(
        HTTP_JOIN_TOKEN_OK_RESPONSE,
        &[
            CLI_JOIN_TOKEN_COMMAND,
            CLI_TTL_SECONDS_FLAG,
            ttl_seconds.as_str(),
            CLI_JSON_FLAG,
        ],
    );
    result.expect("join-token command");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(JOIN_TOKEN_RESPONSE_JSON).expect("join token fixture");
    assert_eq!(actual, expected);
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(JOIN_TOKENS_PATH));
}

#[test]
fn join_token_default_output_is_only_the_token() {
    let (result, output, requests) =
        run_scripted_command(HTTP_JOIN_TOKEN_OK_RESPONSE, &[CLI_JOIN_TOKEN_COMMAND]);
    result.expect("join-token command");
    assert_eq!(output, [TEST_JOIN_TOKEN, LINE_TERMINATOR].concat());
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(JOIN_TOKENS_PATH));
}

#[test]
fn impact_human_output_prints_path() {
    let (result, output, requests) =
        run_scripted_command(HTTP_IMPACT_OK_RESPONSE, &[CLI_IMPACT_COMMAND, TEST_ROOT]);
    result.expect("impact command");
    let expected = [
        TEST_IMPACT_NODE_ID,
        OUTPUT_PATH_SEPARATOR,
        OUTPUT_EDGE_DEPENDS_ON,
        OUTPUT_STEP_SEPARATOR,
        TEST_IMPACT_NODE_ID,
        LINE_TERMINATOR,
    ]
    .concat();
    assert_eq!(output, expected);
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(IMPACT_PATH));
    assert!(requests[0].contains(ENCODED_ROOT_VALUE));
}

#[test]
fn unauthorized_response_returns_authentication_error() {
    let (result, _output, _requests) =
        run_scripted_command(HTTP_UNAUTHORIZED_RESPONSE, &[CLI_GRAPH_COMMAND]);
    let error = result.expect_err("unauthorized response");
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
    let CliError::Api(ApiError::Problem(problem)) = error else {
        panic!("expected API problem error");
    };
    assert_eq!(problem.status, HTTP_STATUS_UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
    assert_eq!(classify_problem(&problem), ProblemClass::Authentication);
}

#[test]
fn internal_error_response_returns_server_error() {
    let (result, _output, _requests) = run_scripted_command(
        HTTP_INTERNAL_ERROR_RESPONSE,
        &[CLI_WHERE_COMMAND, TEST_QUERY],
    );
    let error = result.expect_err("internal server error");
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
    let CliError::Api(ApiError::Problem(problem)) = error else {
        panic!("expected API problem error");
    };
    assert_eq!(problem.status, HTTP_STATUS_INTERNAL_SERVER_ERROR);
    assert_eq!(problem.code, PROBLEM_CODE_INTERNAL);
    assert_eq!(classify_problem(&problem), ProblemClass::Server);
}

#[test]
fn impact_ambiguous_response_returns_domain_error() {
    let (result, _output, _requests) = run_scripted_command(
        HTTP_IMPACT_AMBIGUOUS_RESPONSE,
        &[CLI_IMPACT_COMMAND, TEST_ROOT],
    );
    let error = result.expect_err("ambiguous impact root");
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
    let CliError::Api(ApiError::Problem(problem)) = error else {
        panic!("expected API problem error");
    };
    assert_eq!(problem.status, HTTP_STATUS_CONFLICT);
    assert_eq!(problem.code, PROBLEM_CODE_IMPACT_ROOT_AMBIGUOUS);
    assert_eq!(
        problem.candidates,
        vec![TEST_CANDIDATE_ONE.to_owned(), TEST_CANDIDATE_TWO.to_owned()]
    );
    assert_eq!(classify_problem(&problem), ProblemClass::Domain);
}

#[test]
fn impact_not_found_returns_problem_error() {
    let (result, _output, _requests) = run_scripted_command(
        HTTP_IMPACT_NOT_FOUND_RESPONSE,
        &[CLI_IMPACT_COMMAND, TEST_ROOT],
    );
    let error = result.expect_err("missing impact root");
    let CliError::Api(ApiError::Problem(problem)) = error else {
        panic!("expected API problem error");
    };
    assert_eq!(problem.code, PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND);
}

#[test]
fn impact_not_found_response_has_domain_exit_code() {
    let (result, _output, _requests) = run_scripted_command(
        HTTP_IMPACT_NOT_FOUND_RESPONSE,
        &[CLI_IMPACT_COMMAND, TEST_ROOT],
    );
    let error = result.expect_err("missing impact root");
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
    let CliError::Api(ApiError::Problem(problem)) = error else {
        panic!("expected API problem error");
    };
    assert_eq!(problem.status, HTTP_STATUS_NOT_FOUND);
    assert_eq!(problem.code, PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND);
}

#[test]
fn missing_token_file_fails_without_api_request() {
    let server = ScriptedHttpServer::start(vec![HTTP_GRAPH_OK_RESPONSE.to_vec()]);
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let missing_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    let server_url = server.get_url().to_string();
    let command_line =
        parse_test_command_line(&server_url, &missing_path, &[CLI_WHERE_COMMAND, TEST_QUERY]);
    let (result, _output) = run_test_command(command_line);
    let error = result.expect_err("missing token file");
    assert!(matches!(
        error,
        CliError::Token(TokenError::Missing { path }) if path == missing_path
    ));
    assert!(server.get_requests().is_empty());
}

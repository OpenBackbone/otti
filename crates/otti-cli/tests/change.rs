//! Coordination change subcommands: parsing, API client, output and outcomes.

mod common;

use std::process::Command;

use clap::Parser;
use common::constant::*;
use common::write_test_token_file;
use otti_api::constant::{
    AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_SEPARATOR, CHANGE_ABANDON_PATH,
    CHANGE_CLOSE_PATH, CHANGE_PATH, CHANGE_RENEW_PATH, CHANGES_PATH, PROBLEM_CODE_CHANGE_CONFLICT,
    PROBLEM_CODE_CHANGE_INVALID_LEASE, PROBLEM_CODE_CHANGE_NOT_FOUND, PROBLEM_CODE_CHANGE_NOT_OPEN,
    PROBLEM_CODE_CHANGE_TOUCH_AMBIGUOUS, PROBLEM_CODE_CHANGE_TOUCH_NOT_FOUND,
    PROBLEM_CODE_FORBIDDEN,
};
use otti_api::{Change, ChangeOpenRequest, ChangeOpenResponse, ChangeRenewRequest, Problem};
use otti_cli::api::{ApiClient, ApiError, ProblemClass, classify_problem};
use otti_cli::change::{
    build_change_open_request, build_change_renew_request, format_change, format_change_list,
    format_change_open_response, run_change,
};
use otti_cli::cli::{
    ChangeAbandonOptions, ChangeCloseOptions, ChangeCommand, ChangeListOptions, ChangeOpenOptions,
    ChangeOptions, ChangeRenewOptions, ChangeShowOptions, CommandLine, CommandLineCommand,
};
use otti_cli::config::CliConfig;
use otti_cli::constant::{
    AUTHORIZATION_HEADER_NAME, CHANGE_ID_PATH_PLACEHOLDER, CLI_PROGRAM_NAME, EXIT_CODE_CONFLICT,
    EXIT_CODE_FAILURE, LINE_TERMINATOR, OUTPUT_CHANGE_ACTOR_LABEL,
    OUTPUT_CHANGE_BLAST_RADIUS_LABEL, OUTPUT_CHANGE_BLAST_RADIUS_SOURCE_LABEL,
    OUTPUT_CHANGE_BLOCK_SEPARATOR, OUTPUT_CHANGE_CLOSED_LABEL, OUTPUT_CHANGE_EXPIRES_LABEL,
    OUTPUT_CHANGE_ID_LABEL, OUTPUT_CHANGE_INTENT_LABEL, OUTPUT_CHANGE_OPENED_LABEL,
    OUTPUT_CHANGE_OVERRIDE_LABEL, OUTPUT_CHANGE_OVERRIDE_REASON_LABEL, OUTPUT_CHANGE_STATE_CLOSED,
    OUTPUT_CHANGE_STATE_LABEL, OUTPUT_CHANGE_STATE_OPEN, OUTPUT_CHANGE_TOUCH_LABEL,
    OUTPUT_EDGE_DEPENDS_ON, OUTPUT_FIELD_LABEL_SEPARATOR, OUTPUT_PATH_SEPARATOR,
    OUTPUT_STEP_SEPARATOR, PATH_PARENT_DIRECTORY, PROBLEM_CONFLICTS_PREFIX,
    USAGE_INVALID_CHANGE_ID_PREFIX,
};
use otti_cli::error::{CliError, CommandExitCode};
use otti_test_support::ScriptedHttpServer;
use otti_test_support::constant::HTTP_HEADER_TERMINATOR;

fn parse_change(fixture: &str) -> Change {
    serde_json::from_str(fixture).expect("change fixture")
}

fn parse_change_open_response(fixture: &str) -> ChangeOpenResponse {
    serde_json::from_str(fixture).expect("change open response fixture")
}

fn parse_change_options(arguments: &[&str]) -> ChangeOptions {
    let command_line = CommandLine::try_parse_from(arguments).expect("parse change command");
    let CommandLineCommand::Change(options) = command_line.command else {
        panic!("expected change subcommand");
    };
    options
}

fn build_change_options(action: ChangeCommand) -> ChangeOptions {
    ChangeOptions { action }
}

fn build_test_open_options(json: bool) -> ChangeOpenOptions {
    ChangeOpenOptions {
        intent: TEST_CHANGE_INTENT.to_owned(),
        actor: TEST_CHANGE_ACTOR.to_owned(),
        touch: vec![TEST_CHANGE_TOUCH_TEXT.to_owned()],
        lease_seconds: Some(TEST_CHANGE_LEASE_SECONDS),
        override_reason: Some(TEST_CHANGE_OVERRIDE_REASON.to_owned()),
        json,
    }
}

fn build_test_renew_options(lease_seconds: Option<u32>, json: bool) -> ChangeRenewOptions {
    ChangeRenewOptions {
        id: TEST_CHANGE_ID.to_owned(),
        lease_seconds,
        json,
    }
}

fn build_test_show_options(id: &str, json: bool) -> ChangeShowOptions {
    ChangeShowOptions {
        id: id.to_owned(),
        json,
    }
}

fn build_test_close_options(json: bool) -> ChangeCloseOptions {
    ChangeCloseOptions {
        id: TEST_CHANGE_ID.to_owned(),
        json,
    }
}

fn build_test_abandon_options(json: bool) -> ChangeAbandonOptions {
    ChangeAbandonOptions {
        id: TEST_CHANGE_ID.to_owned(),
        json,
    }
}

fn build_test_list_options(json: bool) -> ChangeListOptions {
    ChangeListOptions { json }
}

fn build_id_change_actions(id: &str) -> [ChangeCommand; 4] {
    [
        ChangeCommand::Show(build_test_show_options(id, false)),
        ChangeCommand::Renew(ChangeRenewOptions {
            id: id.to_owned(),
            lease_seconds: None,
            json: false,
        }),
        ChangeCommand::Close(ChangeCloseOptions {
            id: id.to_owned(),
            json: false,
        }),
        ChangeCommand::Abandon(ChangeAbandonOptions {
            id: id.to_owned(),
            json: false,
        }),
    ]
}

fn assert_empty_object_request(raw_request: &str) {
    assert_eq!(
        parse_request_body(raw_request),
        EMPTY_REQUEST_BODY,
        "close and abandon requests must send an empty JSON object"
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

fn build_expected_change_uri(template: &str, id: &str) -> String {
    template.replace(CHANGE_ID_PATH_PLACEHOLDER, id)
}

fn build_expected_authorization() -> String {
    [
        AUTHORIZATION_HEADER_NAME,
        HTTP_HEADER_NAME_VALUE_SEPARATOR,
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        TEST_ADMIN_TOKEN,
    ]
    .concat()
}

fn assert_request_line(raw_request: &str, method_prefix: &str, path: &str) {
    let expected = [
        method_prefix,
        path,
        HTTP_REQUEST_LINE_VERSION_SUFFIX,
        HTTP_REQUEST_LINE_TERMINATOR,
    ]
    .concat();
    assert!(
        raw_request.starts_with(&expected),
        "request line must match {expected:?}"
    );
}

fn assert_bearer_authorization(request: &str) {
    let expected = build_expected_authorization();
    assert!(
        request.contains(&expected),
        "request must carry bearer token"
    );
}

fn build_test_change_open_request() -> ChangeOpenRequest {
    ChangeOpenRequest {
        intent: TEST_CHANGE_INTENT.to_owned(),
        actor: TEST_CHANGE_ACTOR.to_owned(),
        touches: vec![TEST_CHANGE_TOUCH_TEXT.to_owned()],
        lease_seconds: Some(TEST_CHANGE_LEASE_SECONDS),
        override_reason: Some(TEST_CHANGE_OVERRIDE_REASON.to_owned()),
    }
}

fn format_change_field(label: &str, value: &str) -> String {
    [label, OUTPUT_FIELD_LABEL_SEPARATOR, value].concat()
}

fn format_change_touch_line(text: &str, node: &str) -> String {
    [
        OUTPUT_CHANGE_TOUCH_LABEL,
        OUTPUT_FIELD_LABEL_SEPARATOR,
        text,
        OUTPUT_PATH_SEPARATOR,
        node,
    ]
    .concat()
}

fn build_open_human_block() -> String {
    build_overridden_human_block(TEST_CHANGE_EXPIRES_AT)
}

fn build_renewed_human_block() -> String {
    build_overridden_human_block(TEST_CHANGE_RENEWED_EXPIRES_AT)
}

fn build_overridden_human_block(expires_at: &str) -> String {
    [
        format_change_field(OUTPUT_CHANGE_ID_LABEL, TEST_CHANGE_ID),
        format_change_field(OUTPUT_CHANGE_STATE_LABEL, OUTPUT_CHANGE_STATE_OPEN),
        format_change_field(OUTPUT_CHANGE_INTENT_LABEL, TEST_CHANGE_INTENT),
        format_change_field(OUTPUT_CHANGE_ACTOR_LABEL, TEST_CHANGE_ACTOR),
        format_change_touch_line(TEST_CHANGE_TOUCH_TEXT, TEST_CHANGE_TOUCH_NODE_ID),
        format_change_field(OUTPUT_CHANGE_OPENED_LABEL, TEST_CHANGE_OPENED_AT),
        format_change_field(OUTPUT_CHANGE_EXPIRES_LABEL, expires_at),
        format_change_field(OUTPUT_CHANGE_OVERRIDE_LABEL, TEST_CHANGE_OVERRIDDEN_ID),
        format_change_field(
            OUTPUT_CHANGE_OVERRIDE_REASON_LABEL,
            TEST_CHANGE_OVERRIDE_REASON,
        ),
    ]
    .join(LINE_TERMINATOR)
}

fn build_closed_human_block() -> String {
    [
        format_change_field(OUTPUT_CHANGE_ID_LABEL, TEST_CHANGE_CLOSED_ID),
        format_change_field(OUTPUT_CHANGE_STATE_LABEL, OUTPUT_CHANGE_STATE_CLOSED),
        format_change_field(OUTPUT_CHANGE_INTENT_LABEL, TEST_CHANGE_CLOSED_INTENT),
        format_change_field(OUTPUT_CHANGE_ACTOR_LABEL, TEST_CHANGE_CLOSED_ACTOR),
        format_change_touch_line(
            TEST_CHANGE_CLOSED_TOUCH_TEXT,
            TEST_CHANGE_CLOSED_TOUCH_NODE_ID,
        ),
        format_change_field(OUTPUT_CHANGE_OPENED_LABEL, TEST_CHANGE_CLOSED_OPENED_AT),
        format_change_field(OUTPUT_CHANGE_EXPIRES_LABEL, TEST_CHANGE_CLOSED_EXPIRES_AT),
        format_change_field(OUTPUT_CHANGE_CLOSED_LABEL, TEST_CHANGE_CLOSED_AT),
    ]
    .join(LINE_TERMINATOR)
}

fn build_open_human_output() -> String {
    build_human_output(&build_open_human_block())
}

fn build_open_response_human_output() -> String {
    let source = [
        OUTPUT_CHANGE_BLAST_RADIUS_SOURCE_LABEL,
        OUTPUT_FIELD_LABEL_SEPARATOR,
        TEST_CHANGE_TOUCH_TEXT,
        OUTPUT_PATH_SEPARATOR,
        TEST_CHANGE_TOUCH_NODE_ID,
    ]
    .concat();
    let entry = [
        TEST_CHANGE_BLAST_RADIUS_ENTRY_NODE_ID,
        OUTPUT_PATH_SEPARATOR,
        OUTPUT_EDGE_DEPENDS_ON,
        OUTPUT_STEP_SEPARATOR,
        TEST_CHANGE_BLAST_RADIUS_ENTRY_NODE_ID,
    ]
    .concat();
    let section = [
        [OUTPUT_CHANGE_BLAST_RADIUS_LABEL, OUTPUT_STEP_SEPARATOR].concat(),
        source,
        entry,
    ]
    .join(LINE_TERMINATOR);
    [
        build_open_human_block().as_str(),
        LINE_TERMINATOR,
        section.as_str(),
        LINE_TERMINATOR,
    ]
    .concat()
}

fn build_renewed_human_output() -> String {
    build_human_output(&build_renewed_human_block())
}

fn build_closed_human_output() -> String {
    build_human_output(&build_closed_human_block())
}

fn build_human_output(block: &str) -> String {
    [block, LINE_TERMINATOR].concat()
}

fn run_scripted_change(
    response: &[u8],
    options: ChangeOptions,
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
    let client = ApiClient::new(server_url);
    let mut output = Vec::new();
    let result = run_change(&options, &config, &client, &mut output);
    let text = String::from_utf8(output).expect("command output is UTF-8");
    let requests = server.get_requests();
    (result, text, requests)
}

fn expect_problem_error(result: Result<(), CliError>) -> Problem {
    match result {
        Err(CliError::Api(ApiError::Problem(problem))) => *problem,
        other => panic!("expected problem error, got {other:?}"),
    }
}

fn parse_problem_fixture(fixture: &str) -> Problem {
    serde_json::from_str(fixture).expect("problem fixture")
}

#[test]
fn change_open_parses_all_flags() {
    let lease_seconds = TEST_CHANGE_LEASE_SECONDS.to_string();
    let options = parse_change_options(&[
        CLI_PROGRAM_NAME,
        CLI_CHANGE_COMMAND,
        CLI_CHANGE_OPEN_COMMAND,
        CLI_INTENT_FLAG,
        TEST_CHANGE_INTENT,
        CLI_ACTOR_FLAG,
        TEST_CHANGE_ACTOR,
        CLI_TOUCH_FLAG,
        TEST_CHANGE_TOUCH_TEXT,
        CLI_LEASE_SECONDS_FLAG,
        lease_seconds.as_str(),
        CLI_OVERRIDE_REASON_FLAG,
        TEST_CHANGE_OVERRIDE_REASON,
        CLI_JSON_FLAG,
    ]);
    let ChangeCommand::Open(open_options) = options.action else {
        panic!("expected change open subcommand");
    };
    assert_eq!(open_options.intent, TEST_CHANGE_INTENT);
    assert_eq!(open_options.actor, TEST_CHANGE_ACTOR);
    assert_eq!(open_options.touch, vec![TEST_CHANGE_TOUCH_TEXT]);
    assert_eq!(open_options.lease_seconds, Some(TEST_CHANGE_LEASE_SECONDS));
    assert_eq!(
        open_options.override_reason.as_deref(),
        Some(TEST_CHANGE_OVERRIDE_REASON)
    );
    assert!(open_options.json);
}

#[test]
fn change_open_keeps_repeated_touches_in_order() {
    let options = parse_change_options(&[
        CLI_PROGRAM_NAME,
        CLI_CHANGE_COMMAND,
        CLI_CHANGE_OPEN_COMMAND,
        CLI_INTENT_FLAG,
        TEST_CHANGE_INTENT,
        CLI_ACTOR_FLAG,
        TEST_CHANGE_ACTOR,
        CLI_TOUCH_FLAG,
        TEST_CHANGE_TOUCH_TEXT,
        CLI_TOUCH_FLAG,
        TEST_CHANGE_CLOSED_TOUCH_TEXT,
    ]);
    let ChangeCommand::Open(open_options) = options.action else {
        panic!("expected change open subcommand");
    };
    assert_eq!(
        open_options.touch,
        vec![TEST_CHANGE_TOUCH_TEXT, TEST_CHANGE_CLOSED_TOUCH_TEXT]
    );
    assert_eq!(open_options.lease_seconds, None);
    assert_eq!(open_options.override_reason, None);
    assert!(!open_options.json);
}

#[test]
fn change_open_requires_intent_actor_and_touch() {
    for missing in [
        vec![
            CLI_PROGRAM_NAME,
            CLI_CHANGE_COMMAND,
            CLI_CHANGE_OPEN_COMMAND,
            CLI_ACTOR_FLAG,
            TEST_CHANGE_ACTOR,
            CLI_TOUCH_FLAG,
            TEST_CHANGE_TOUCH_TEXT,
        ],
        vec![
            CLI_PROGRAM_NAME,
            CLI_CHANGE_COMMAND,
            CLI_CHANGE_OPEN_COMMAND,
            CLI_INTENT_FLAG,
            TEST_CHANGE_INTENT,
            CLI_TOUCH_FLAG,
            TEST_CHANGE_TOUCH_TEXT,
        ],
        vec![
            CLI_PROGRAM_NAME,
            CLI_CHANGE_COMMAND,
            CLI_CHANGE_OPEN_COMMAND,
            CLI_INTENT_FLAG,
            TEST_CHANGE_INTENT,
            CLI_ACTOR_FLAG,
            TEST_CHANGE_ACTOR,
        ],
    ] {
        assert!(CommandLine::try_parse_from(missing).is_err());
    }
}

#[test]
fn change_list_parses_and_defaults_to_human_output() {
    let options = parse_change_options(&[
        CLI_PROGRAM_NAME,
        CLI_CHANGE_COMMAND,
        CLI_CHANGE_LIST_COMMAND,
    ]);
    let ChangeCommand::List(list_options) = options.action else {
        panic!("expected change list subcommand");
    };
    assert!(!list_options.json);

    let json_options = parse_change_options(&[
        CLI_PROGRAM_NAME,
        CLI_CHANGE_COMMAND,
        CLI_CHANGE_LIST_COMMAND,
        CLI_JSON_FLAG,
    ]);
    let ChangeCommand::List(list_options) = json_options.action else {
        panic!("expected change list subcommand");
    };
    assert!(list_options.json);
}

#[test]
fn change_show_parses_id_and_json_flag() {
    let options = parse_change_options(&[
        CLI_PROGRAM_NAME,
        CLI_CHANGE_COMMAND,
        CLI_CHANGE_SHOW_COMMAND,
        TEST_CHANGE_ID,
        CLI_JSON_FLAG,
    ]);
    let ChangeCommand::Show(show_options) = options.action else {
        panic!("expected change show subcommand");
    };
    assert_eq!(show_options.id, TEST_CHANGE_ID);
    assert!(show_options.json);
}

#[test]
fn change_renew_parses_id_lease_and_json_flag() {
    let lease_seconds = TEST_CHANGE_RENEWED_LEASE_SECONDS.to_string();
    let options = parse_change_options(&[
        CLI_PROGRAM_NAME,
        CLI_CHANGE_COMMAND,
        CLI_CHANGE_RENEW_COMMAND,
        TEST_CHANGE_ID,
        CLI_LEASE_SECONDS_FLAG,
        lease_seconds.as_str(),
        CLI_JSON_FLAG,
    ]);
    let ChangeCommand::Renew(renew_options) = options.action else {
        panic!("expected change renew subcommand");
    };
    assert_eq!(renew_options.id, TEST_CHANGE_ID);
    assert_eq!(
        renew_options.lease_seconds,
        Some(TEST_CHANGE_RENEWED_LEASE_SECONDS)
    );
    assert!(renew_options.json);
}

#[test]
fn change_renew_defaults_to_stored_lease_and_human_output() {
    let options = parse_change_options(&[
        CLI_PROGRAM_NAME,
        CLI_CHANGE_COMMAND,
        CLI_CHANGE_RENEW_COMMAND,
        TEST_CHANGE_ID,
    ]);
    let ChangeCommand::Renew(renew_options) = options.action else {
        panic!("expected change renew subcommand");
    };
    assert_eq!(renew_options.lease_seconds, None);
    assert!(!renew_options.json);
}

#[test]
fn change_close_parses_id_and_json_flag() {
    let options = parse_change_options(&[
        CLI_PROGRAM_NAME,
        CLI_CHANGE_COMMAND,
        CLI_CHANGE_CLOSE_COMMAND,
        TEST_CHANGE_ID,
        CLI_JSON_FLAG,
    ]);
    let ChangeCommand::Close(close_options) = options.action else {
        panic!("expected change close subcommand");
    };
    assert_eq!(close_options.id, TEST_CHANGE_ID);
    assert!(close_options.json);
}

#[test]
fn change_abandon_parses_id_and_human_output() {
    let options = parse_change_options(&[
        CLI_PROGRAM_NAME,
        CLI_CHANGE_COMMAND,
        CLI_CHANGE_ABANDON_COMMAND,
        TEST_CHANGE_ID,
    ]);
    let ChangeCommand::Abandon(abandon_options) = options.action else {
        panic!("expected change abandon subcommand");
    };
    assert_eq!(abandon_options.id, TEST_CHANGE_ID);
    assert!(!abandon_options.json);
}

#[test]
fn change_show_requires_id() {
    let result = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_CHANGE_COMMAND,
        CLI_CHANGE_SHOW_COMMAND,
    ]);
    assert!(result.is_err());
}

#[test]
fn build_change_open_request_maps_options() {
    let options = build_test_open_options(false);
    assert_eq!(
        build_change_open_request(&options),
        build_test_change_open_request()
    );
}

#[test]
fn build_change_renew_request_maps_lease() {
    let options = build_test_renew_options(Some(TEST_CHANGE_RENEWED_LEASE_SECONDS), false);
    assert_eq!(
        build_change_renew_request(&options),
        ChangeRenewRequest {
            lease_seconds: Some(TEST_CHANGE_RENEWED_LEASE_SECONDS),
        }
    );
    let stored_options = build_test_renew_options(None, false);
    assert_eq!(
        build_change_renew_request(&stored_options),
        ChangeRenewRequest {
            lease_seconds: None
        }
    );
}

#[test]
fn api_client_list_changes_gets_changes_path_and_parses() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGES_LIST_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let changes = client.list_changes(TEST_ADMIN_TOKEN).expect("list changes");
    let expected: Vec<Change> = serde_json::from_str(CHANGES_LIST_JSON).expect("changes fixture");
    assert_eq!(changes, expected);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert_request_line(&requests[0], HTTP_GET_METHOD_PREFIX, CHANGES_PATH);
    assert_bearer_authorization(&requests[0]);
}

#[test]
fn api_client_open_change_posts_request_and_parses_response() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_OPEN_CREATED_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let request = build_test_change_open_request();
    let response = client
        .open_change(TEST_ADMIN_TOKEN, &request)
        .expect("open change");
    assert_eq!(
        response,
        parse_change_open_response(CHANGE_OPEN_RESPONSE_JSON)
    );
    assert_eq!(response.blast_radius.len(), 1);
    assert_eq!(
        response.blast_radius[0].entries[0].public_id,
        TEST_CHANGE_BLAST_RADIUS_ENTRY_PUBLIC_ID
    );

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, CHANGES_PATH);
    assert_bearer_authorization(&requests[0]);
    let actual_request: ChangeOpenRequest =
        serde_json::from_str(parse_request_body(&requests[0])).expect("open request JSON");
    assert_eq!(actual_request, request);
}

#[test]
fn api_client_get_change_gets_change_path_and_parses() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_SHOW_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let change = client
        .get_change(TEST_ADMIN_TOKEN, TEST_CHANGE_ID)
        .expect("get change");
    assert_eq!(change, parse_change(CHANGE_OPEN_JSON));

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_PATH, TEST_CHANGE_ID);
    assert_request_line(&requests[0], HTTP_GET_METHOD_PREFIX, &expected_path);
    assert_bearer_authorization(&requests[0]);
}

#[test]
fn api_client_renew_change_posts_request_with_lease() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_RENEW_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let request = ChangeRenewRequest {
        lease_seconds: Some(TEST_CHANGE_RENEWED_LEASE_SECONDS),
    };
    let change = client
        .renew_change(TEST_ADMIN_TOKEN, TEST_CHANGE_ID, &request)
        .expect("renew change");
    assert_eq!(change, parse_change(CHANGE_RENEWED_JSON));

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_RENEW_PATH, TEST_CHANGE_ID);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, &expected_path);
    assert_bearer_authorization(&requests[0]);
    let actual_request: ChangeRenewRequest =
        serde_json::from_str(parse_request_body(&requests[0])).expect("renew request JSON");
    assert_eq!(actual_request, request);
}

#[test]
fn api_client_renew_change_without_lease_sends_null_lease() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_RENEW_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let request = ChangeRenewRequest {
        lease_seconds: None,
    };
    client
        .renew_change(TEST_ADMIN_TOKEN, TEST_CHANGE_ID, &request)
        .expect("renew change");

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_RENEW_PATH, TEST_CHANGE_ID);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, &expected_path);
    let body: serde_json::Value =
        serde_json::from_str(parse_request_body(&requests[0])).expect("renew request JSON");
    assert!(
        body.get(CHANGE_LEASE_SECONDS_KEY)
            .is_some_and(serde_json::Value::is_null),
        "renew without lease must send null lease_seconds"
    );
    let actual_request: ChangeRenewRequest =
        serde_json::from_value(body).expect("renew request JSON");
    assert_eq!(actual_request, request);
}

#[test]
fn api_client_encodes_change_ids_as_one_path_segment() {
    for (id, encoded_id) in ENCODED_CHANGE_ID_CASES {
        let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_SHOW_OK_RESPONSE.to_vec()]);
        let client = ApiClient::new(server.get_url());
        let change = client.get_change(TEST_ADMIN_TOKEN, id).expect("get change");
        assert_eq!(change, parse_change(CHANGE_OPEN_JSON));

        let requests = server.get_requests();
        assert_eq!(requests.len(), 1);
        let expected_path = build_expected_change_uri(CHANGE_PATH, encoded_id);
        assert_request_line(&requests[0], HTTP_GET_METHOD_PREFIX, &expected_path);
        assert_bearer_authorization(&requests[0]);
    }
}

#[test]
fn api_client_change_preserves_server_base_path() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_SHOW_OK_RESPONSE.to_vec()]);
    let mut server_url = server.get_url();
    server_url.set_path(TEST_SERVER_BASE_PATH);
    let client = ApiClient::new(server_url);
    client
        .get_change(TEST_ADMIN_TOKEN, CHANGE_ID_WITH_SLASH)
        .expect("get change");

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let expected_path = [
        TEST_SERVER_BASE_PATH,
        build_expected_change_uri(CHANGE_PATH, ENCODED_CHANGE_ID_WITH_SLASH).as_str(),
    ]
    .concat();
    assert_request_line(&requests[0], HTTP_GET_METHOD_PREFIX, &expected_path);
}

#[test]
fn api_client_close_change_encodes_nested_traversal_id() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_CLOSED_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let change = client
        .close_change(TEST_ADMIN_TOKEN, CHANGE_ID_WITH_NESTED_TRAVERSAL)
        .expect("close change");
    assert_eq!(change, parse_change(CHANGE_CLOSED_JSON));

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let expected_path =
        build_expected_change_uri(CHANGE_CLOSE_PATH, ENCODED_CHANGE_ID_WITH_NESTED_TRAVERSAL);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, &expected_path);
    assert_bearer_authorization(&requests[0]);
}

#[test]
fn run_change_show_encodes_id_with_slash() {
    let options = build_change_options(ChangeCommand::Show(build_test_show_options(
        CHANGE_ID_WITH_SLASH,
        false,
    )));
    let (result, output, requests) = run_scripted_change(HTTP_CHANGE_SHOW_OK_RESPONSE, options);
    result.expect("show change");
    assert_eq!(output, build_open_human_output());
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_PATH, ENCODED_CHANGE_ID_WITH_SLASH);
    assert_request_line(&requests[0], HTTP_GET_METHOD_PREFIX, &expected_path);
}

#[test]
fn run_change_close_encodes_nested_traversal_id() {
    let options = build_change_options(ChangeCommand::Close(ChangeCloseOptions {
        id: CHANGE_ID_WITH_NESTED_TRAVERSAL.to_owned(),
        json: false,
    }));
    let (result, _output, requests) = run_scripted_change(HTTP_CHANGE_CLOSED_OK_RESPONSE, options);
    result.expect("close change");
    assert_eq!(requests.len(), 1);
    let expected_path =
        build_expected_change_uri(CHANGE_CLOSE_PATH, ENCODED_CHANGE_ID_WITH_NESTED_TRAVERSAL);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, &expected_path);
}

#[test]
fn run_change_rejects_invalid_change_ids_before_request() {
    for id in INVALID_CHANGE_IDS {
        for action in build_id_change_actions(id) {
            let options = build_change_options(action);
            let (result, output, requests) =
                run_scripted_change(HTTP_CHANGE_SHOW_OK_RESPONSE, options);
            let error = result.expect_err("invalid change ID");
            assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
            let CliError::Usage(message) = &error else {
                panic!("expected usage error");
            };
            assert_eq!(message, &[USAGE_INVALID_CHANGE_ID_PREFIX, id].concat());
            assert!(output.is_empty());
            assert!(requests.is_empty());
        }
    }
}

#[test]
fn change_show_invalid_id_binary_exits_with_usage_error() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_SHOW_OK_RESPONSE.to_vec()]);
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = write_test_token_file(temp_dir.path());
    let server_url = server.get_url().to_string();
    let token_file = token_path.to_string_lossy().into_owned();
    let output = Command::new(env!("CARGO_BIN_EXE_otti"))
        .args([
            CLI_SERVER_FLAG,
            server_url.as_str(),
            CLI_TOKEN_FILE_FLAG,
            token_file.as_str(),
            CLI_CHANGE_COMMAND,
            CLI_CHANGE_SHOW_COMMAND,
            PATH_PARENT_DIRECTORY,
        ])
        .output()
        .expect("run otti");
    assert_eq!(output.status.code(), Some(i32::from(EXIT_CODE_FAILURE)));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains(USAGE_INVALID_CHANGE_ID_PREFIX));
    assert!(stderr.contains(PATH_PARENT_DIRECTORY));
    assert!(server.get_requests().is_empty());
}

#[test]
fn api_client_close_change_posts_and_parses() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_CLOSED_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let change = client
        .close_change(TEST_ADMIN_TOKEN, TEST_CHANGE_ID)
        .expect("close change");
    assert_eq!(change, parse_change(CHANGE_CLOSED_JSON));

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_CLOSE_PATH, TEST_CHANGE_ID);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, &expected_path);
    assert_bearer_authorization(&requests[0]);
    assert_empty_object_request(&requests[0]);
}

#[test]
fn api_client_abandon_change_posts_and_parses() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_ABANDONED_OK_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let change = client
        .abandon_change(TEST_ADMIN_TOKEN, TEST_CHANGE_ID)
        .expect("abandon change");
    assert_eq!(change, parse_change(CHANGE_ABANDONED_JSON));

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_ABANDON_PATH, TEST_CHANGE_ID);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, &expected_path);
    assert_bearer_authorization(&requests[0]);
    assert_empty_object_request(&requests[0]);
}

#[test]
fn api_client_open_change_returns_conflict_problem() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_CONFLICT_RESPONSE.to_vec()]);
    let client = ApiClient::new(server.get_url());
    let request = build_test_change_open_request();
    let error = client
        .open_change(TEST_ADMIN_TOKEN, &request)
        .expect_err("conflict");
    match error {
        ApiError::Problem(problem) => {
            assert_eq!(problem.code, PROBLEM_CODE_CHANGE_CONFLICT);
            assert_eq!(
                problem.conflicts,
                vec![TEST_CHANGE_ID, TEST_CHANGE_CLOSED_ID]
            );
        }
        other => panic!("expected problem error, got {other:?}"),
    }
}

#[test]
fn format_change_json_prints_change() {
    let change = parse_change(CHANGE_OPEN_JSON);
    let output = format_change(&change, true).expect("format JSON");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(CHANGE_OPEN_JSON).expect("change fixture");
    assert_eq!(actual, expected);
}

#[test]
fn format_change_open_response_json_prints_full_response() {
    let response = parse_change_open_response(CHANGE_OPEN_RESPONSE_JSON);
    let output = format_change_open_response(&response, true).expect("format JSON");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(CHANGE_OPEN_RESPONSE_JSON).expect("response fixture");
    assert_eq!(actual, expected);
    assert!(actual.get(OUTPUT_CHANGE_BLAST_RADIUS_LABEL).is_some());
}

#[test]
fn format_change_open_response_human_appends_blast_radius_section() {
    let response = parse_change_open_response(CHANGE_OPEN_RESPONSE_JSON);
    let output = format_change_open_response(&response, false).expect("format human output");
    assert_eq!(output, build_open_response_human_output());
    assert!(output.starts_with(&build_open_human_output()));
    assert!(output.contains(OUTPUT_CHANGE_BLAST_RADIUS_SOURCE_LABEL));
    assert!(output.contains(TEST_CHANGE_BLAST_RADIUS_ENTRY_NODE_ID));
}

#[test]
fn format_change_human_prints_block_with_id_first() {
    let change = parse_change(CHANGE_OPEN_JSON);
    let output = format_change(&change, false).expect("format human output");
    assert_eq!(output, build_open_human_output());
    let first_line = output.lines().next().expect("change output has a line");
    assert_eq!(
        first_line,
        format_change_field(OUTPUT_CHANGE_ID_LABEL, TEST_CHANGE_ID)
    );
}

#[test]
fn format_change_human_closed_prints_closed_timestamp() {
    let change = parse_change(CHANGE_CLOSED_JSON);
    let output = format_change(&change, false).expect("format human output");
    assert_eq!(
        output,
        [build_closed_human_block().as_str(), LINE_TERMINATOR].concat()
    );
}

#[test]
fn format_change_list_json_prints_array() {
    let changes: Vec<Change> =
        serde_json::from_str(CHANGES_LIST_JSON).expect("changes list fixture");
    let output = format_change_list(&changes, true).expect("format JSON");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(CHANGES_LIST_JSON).expect("changes list fixture");
    assert_eq!(actual, expected);
}

#[test]
fn format_change_list_human_prints_blocks() {
    let changes: Vec<Change> =
        serde_json::from_str(CHANGES_LIST_JSON).expect("changes list fixture");
    let output = format_change_list(&changes, false).expect("format human output");
    let expected = [
        build_open_human_block().as_str(),
        OUTPUT_CHANGE_BLOCK_SEPARATOR,
        build_closed_human_block().as_str(),
        LINE_TERMINATOR,
    ]
    .concat();
    assert_eq!(output, expected);
}

#[test]
fn format_change_list_human_empty_is_empty() {
    let output = format_change_list(&[], false).expect("format empty output");
    assert!(output.is_empty());
}

#[test]
fn run_change_open_human_writes_change_and_posts_request() {
    let options = build_change_options(ChangeCommand::Open(build_test_open_options(false)));
    let (result, output, requests) =
        run_scripted_change(HTTP_CHANGE_OPEN_CREATED_RESPONSE, options);
    result.expect("open change");
    assert_eq!(output, build_open_response_human_output());
    let first_line = output.lines().next().expect("change output has a line");
    assert_eq!(
        first_line,
        format_change_field(OUTPUT_CHANGE_ID_LABEL, TEST_CHANGE_ID)
    );
    assert_eq!(requests.len(), 1);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, CHANGES_PATH);
    assert_bearer_authorization(&requests[0]);
    let actual_request: ChangeOpenRequest =
        serde_json::from_str(parse_request_body(&requests[0])).expect("open request JSON");
    assert_eq!(actual_request, build_test_change_open_request());
}

#[test]
fn run_change_open_json_writes_change() {
    let options = build_change_options(ChangeCommand::Open(build_test_open_options(true)));
    let (result, output, requests) =
        run_scripted_change(HTTP_CHANGE_OPEN_CREATED_RESPONSE, options);
    result.expect("open change");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(CHANGE_OPEN_RESPONSE_JSON).expect("change open response fixture");
    assert_eq!(actual, expected);
    assert_eq!(
        actual.get(OUTPUT_CHANGE_BLAST_RADIUS_LABEL),
        expected.get(OUTPUT_CHANGE_BLAST_RADIUS_LABEL)
    );
    assert_eq!(requests.len(), 1);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, CHANGES_PATH);
}

#[test]
fn run_change_list_json_writes_changes() {
    let options = build_change_options(ChangeCommand::List(build_test_list_options(true)));
    let (result, output, requests) = run_scripted_change(HTTP_CHANGES_LIST_OK_RESPONSE, options);
    result.expect("list changes");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(CHANGES_LIST_JSON).expect("changes list fixture");
    assert_eq!(actual, expected);
    assert_eq!(requests.len(), 1);
    assert_request_line(&requests[0], HTTP_GET_METHOD_PREFIX, CHANGES_PATH);
}

#[test]
fn run_change_show_human_writes_change() {
    let options = build_change_options(ChangeCommand::Show(build_test_show_options(
        TEST_CHANGE_ID,
        false,
    )));
    let (result, output, requests) = run_scripted_change(HTTP_CHANGE_SHOW_OK_RESPONSE, options);
    result.expect("show change");
    assert_eq!(output, build_open_human_output());
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_PATH, TEST_CHANGE_ID);
    assert_request_line(&requests[0], HTTP_GET_METHOD_PREFIX, &expected_path);
}

#[test]
fn run_change_renew_human_writes_renewed_change() {
    let options = build_change_options(ChangeCommand::Renew(build_test_renew_options(
        Some(TEST_CHANGE_RENEWED_LEASE_SECONDS),
        false,
    )));
    let (result, output, requests) = run_scripted_change(HTTP_CHANGE_RENEW_OK_RESPONSE, options);
    result.expect("renew change");
    assert_eq!(output, build_renewed_human_output());
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_RENEW_PATH, TEST_CHANGE_ID);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, &expected_path);
    let actual_request: ChangeRenewRequest =
        serde_json::from_str(parse_request_body(&requests[0])).expect("renew request JSON");
    assert_eq!(
        actual_request,
        ChangeRenewRequest {
            lease_seconds: Some(TEST_CHANGE_RENEWED_LEASE_SECONDS),
        }
    );
}

#[test]
fn run_change_renew_without_lease_sends_null_lease() {
    let options = build_change_options(ChangeCommand::Renew(build_test_renew_options(None, false)));
    let (result, _output, requests) = run_scripted_change(HTTP_CHANGE_RENEW_OK_RESPONSE, options);
    result.expect("renew change");
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_RENEW_PATH, TEST_CHANGE_ID);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, &expected_path);
    let body: serde_json::Value =
        serde_json::from_str(parse_request_body(&requests[0])).expect("renew request JSON");
    assert!(
        body.get(CHANGE_LEASE_SECONDS_KEY)
            .is_some_and(serde_json::Value::is_null),
        "renew without lease must send null lease_seconds"
    );
    let actual_request: ChangeRenewRequest =
        serde_json::from_value(body).expect("renew request JSON");
    assert_eq!(
        actual_request,
        ChangeRenewRequest {
            lease_seconds: None,
        }
    );
}

#[test]
fn run_change_close_human_writes_closed_change() {
    let options = build_change_options(ChangeCommand::Close(build_test_close_options(false)));
    let (result, output, requests) = run_scripted_change(HTTP_CHANGE_CLOSED_OK_RESPONSE, options);
    result.expect("close change");
    assert_eq!(output, build_closed_human_output());
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_CLOSE_PATH, TEST_CHANGE_ID);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, &expected_path);
    assert_empty_object_request(&requests[0]);
}

#[test]
fn run_change_abandon_json_writes_abandoned_change() {
    let options = build_change_options(ChangeCommand::Abandon(build_test_abandon_options(true)));
    let (result, output, requests) =
        run_scripted_change(HTTP_CHANGE_ABANDONED_OK_RESPONSE, options);
    result.expect("abandon change");
    let actual: serde_json::Value = serde_json::from_str(&output).expect("JSON output");
    let expected: serde_json::Value =
        serde_json::from_str(CHANGE_ABANDONED_JSON).expect("change fixture");
    assert_eq!(actual, expected);
    assert_eq!(requests.len(), 1);
    let expected_path = build_expected_change_uri(CHANGE_ABANDON_PATH, TEST_CHANGE_ID);
    assert_request_line(&requests[0], HTTP_POST_METHOD_PREFIX, &expected_path);
    assert_empty_object_request(&requests[0]);
}

#[test]
fn run_change_open_conflict_returns_conflict_exit_code_and_ids() {
    let options = build_change_options(ChangeCommand::Open(build_test_open_options(false)));
    let (result, _output, _requests) = run_scripted_change(HTTP_CHANGE_CONFLICT_RESPONSE, options);
    let error = result.expect_err("conflict");
    assert_eq!(error.get_exit_code(), CommandExitCode::Conflict);
    assert_eq!(error.get_exit_code().get_code(), EXIT_CODE_CONFLICT);
    let message = error.to_string();
    assert!(message.contains(PROBLEM_CONFLICTS_PREFIX));
    assert!(message.contains(TEST_CHANGE_ID));
    assert!(message.contains(TEST_CHANGE_CLOSED_ID));
}

#[test]
fn change_open_binary_conflict_exits_with_conflict_code_and_stderr_ids() {
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_CONFLICT_RESPONSE.to_vec()]);
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = write_test_token_file(temp_dir.path());
    let server_url = server.get_url().to_string();
    let token_file = token_path.to_string_lossy().into_owned();
    let lease_seconds = TEST_CHANGE_LEASE_SECONDS.to_string();
    let output = Command::new(env!("CARGO_BIN_EXE_otti"))
        .args([
            CLI_SERVER_FLAG,
            server_url.as_str(),
            CLI_TOKEN_FILE_FLAG,
            token_file.as_str(),
            CLI_CHANGE_COMMAND,
            CLI_CHANGE_OPEN_COMMAND,
            CLI_INTENT_FLAG,
            TEST_CHANGE_INTENT,
            CLI_ACTOR_FLAG,
            TEST_CHANGE_ACTOR,
            CLI_TOUCH_FLAG,
            TEST_CHANGE_TOUCH_TEXT,
            CLI_LEASE_SECONDS_FLAG,
            lease_seconds.as_str(),
        ])
        .output()
        .expect("run otti");
    assert_eq!(output.status.code(), Some(i32::from(EXIT_CODE_CONFLICT)));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains(TEST_CHANGE_ID));
    assert!(stderr.contains(TEST_CHANGE_CLOSED_ID));
}

#[test]
fn run_change_open_ambiguous_touch_reports_candidates() {
    let options = build_change_options(ChangeCommand::Open(build_test_open_options(false)));
    let (result, _output, _requests) =
        run_scripted_change(HTTP_CHANGE_TOUCH_AMBIGUOUS_RESPONSE, options);
    let error = result.expect_err("ambiguous touch");
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
    let message = error.to_string();
    assert!(message.contains(PROBLEM_CODE_CHANGE_TOUCH_AMBIGUOUS));
    assert!(message.contains(TEST_CANDIDATE_ONE));
    assert!(message.contains(TEST_CANDIDATE_TWO));
}

#[test]
fn run_change_open_touch_not_found_is_domain() {
    let options = build_change_options(ChangeCommand::Open(build_test_open_options(false)));
    let (result, _output, _requests) =
        run_scripted_change(HTTP_CHANGE_TOUCH_NOT_FOUND_RESPONSE, options);
    let problem = expect_problem_error(result);
    assert_eq!(problem.code, PROBLEM_CODE_CHANGE_TOUCH_NOT_FOUND);
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
}

#[test]
fn run_change_show_not_found_is_domain() {
    let options = build_change_options(ChangeCommand::Show(build_test_show_options(
        MISSING_CHANGE_ID,
        false,
    )));
    let server = ScriptedHttpServer::start(vec![HTTP_CHANGE_NOT_FOUND_RESPONSE.to_vec()]);
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = write_test_token_file(temp_dir.path());
    let server_url = server.get_url();
    let config = CliConfig {
        server_url: server_url.clone(),
        token_file: token_path,
        state_dir: temp_dir.path().to_path_buf(),
    };
    let client = ApiClient::new(server_url);
    let mut output = Vec::new();
    let result = run_change(&options, &config, &client, &mut output);
    let problem = expect_problem_error(result);
    assert_eq!(problem.code, PROBLEM_CODE_CHANGE_NOT_FOUND);
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
}

#[test]
fn run_change_renew_not_open_is_domain() {
    let options = build_change_options(ChangeCommand::Renew(build_test_renew_options(None, false)));
    let (result, _output, _requests) = run_scripted_change(HTTP_CHANGE_NOT_OPEN_RESPONSE, options);
    let problem = expect_problem_error(result);
    assert_eq!(problem.code, PROBLEM_CODE_CHANGE_NOT_OPEN);
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
}

#[test]
fn run_change_open_invalid_lease_is_failure() {
    let options = build_change_options(ChangeCommand::Open(build_test_open_options(false)));
    let (result, _output, _requests) =
        run_scripted_change(HTTP_CHANGE_INVALID_LEASE_RESPONSE, options);
    let problem = expect_problem_error(result);
    assert_eq!(problem.code, PROBLEM_CODE_CHANGE_INVALID_LEASE);
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn run_change_open_forbidden_is_failure() {
    let options = build_change_options(ChangeCommand::Open(build_test_open_options(false)));
    let (result, _output, _requests) = run_scripted_change(HTTP_CHANGE_FORBIDDEN_RESPONSE, options);
    let problem = expect_problem_error(result);
    assert_eq!(problem.code, PROBLEM_CODE_FORBIDDEN);
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn change_conflict_problem_classifies_as_conflict() {
    let problem = parse_problem_fixture(PROBLEM_CHANGE_CONFLICT_JSON);
    assert_eq!(classify_problem(&problem), ProblemClass::Conflict);
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Conflict);
}

#[test]
fn change_touch_ambiguous_problem_classifies_as_domain() {
    let problem = parse_problem_fixture(PROBLEM_CHANGE_TOUCH_AMBIGUOUS_JSON);
    assert_eq!(classify_problem(&problem), ProblemClass::Domain);
    assert_eq!(
        problem.candidates,
        vec![TEST_CANDIDATE_ONE.to_owned(), TEST_CANDIDATE_TWO.to_owned()]
    );
}

#[test]
fn change_invalid_lease_problem_classifies_as_usage_and_failure() {
    let problem = parse_problem_fixture(PROBLEM_CHANGE_INVALID_LEASE_JSON);
    assert_eq!(classify_problem(&problem), ProblemClass::Usage);
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn change_forbidden_problem_classifies_as_authentication() {
    let problem = parse_problem_fixture(PROBLEM_CHANGE_FORBIDDEN_JSON);
    assert_eq!(classify_problem(&problem), ProblemClass::Authentication);
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    assert_eq!(error.get_exit_code(), CommandExitCode::Failure);
}

#[test]
fn conflict_problem_message_lists_conflict_ids() {
    let problem = parse_problem_fixture(PROBLEM_CHANGE_CONFLICT_JSON);
    let error = CliError::Api(ApiError::Problem(Box::new(problem)));
    let message = error.to_string();
    assert!(message.contains(PROBLEM_CONFLICTS_PREFIX));
    assert!(message.contains(TEST_CHANGE_ID));
    assert!(message.contains(TEST_CHANGE_CLOSED_ID));
}

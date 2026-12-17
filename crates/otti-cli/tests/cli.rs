//! Command line parsing for `otti`.

mod common;

use std::path::PathBuf;

use clap::Parser;
use common::constant::*;
use otti_cli::cli::{CommandLine, CommandLineCommand};
use otti_cli::constant::CLI_PROGRAM_NAME;
use url::Url;

#[test]
fn where_parses_query_and_json_flag() {
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_WHERE_COMMAND,
        TEST_QUERY,
        CLI_JSON_FLAG,
    ])
    .expect("parse where command");
    let CommandLineCommand::Where(options) = command_line.command else {
        panic!("expected where subcommand");
    };
    assert_eq!(options.query, TEST_QUERY);
    assert!(options.json);
}

#[test]
fn impact_parses_root_and_json_flag() {
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_IMPACT_COMMAND,
        TEST_ROOT,
        CLI_JSON_FLAG,
    ])
    .expect("parse impact command");
    let CommandLineCommand::Impact(options) = command_line.command else {
        panic!("expected impact subcommand");
    };
    assert_eq!(options.root, TEST_ROOT);
    assert!(options.json);
}

#[test]
fn graph_parses_without_options() {
    let command_line = CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_GRAPH_COMMAND])
        .expect("parse graph command");
    assert!(matches!(command_line.command, CommandLineCommand::Graph));
    assert_eq!(command_line.server, None);
    assert_eq!(command_line.token_file, None);
}

#[test]
fn join_token_parses_ttl_and_json_flag() {
    let ttl_seconds = TEST_TTL_SECONDS.to_string();
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_JOIN_TOKEN_COMMAND,
        CLI_TTL_SECONDS_FLAG,
        ttl_seconds.as_str(),
        CLI_JSON_FLAG,
    ])
    .expect("parse join-token command");
    let CommandLineCommand::JoinToken(options) = command_line.command else {
        panic!("expected join-token subcommand");
    };
    assert_eq!(options.ttl_seconds, Some(TEST_TTL_SECONDS));
    assert!(options.json);
}

#[test]
fn join_token_defaults_to_server_ttl_and_human_output() {
    let command_line = CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_JOIN_TOKEN_COMMAND])
        .expect("parse join-token command");
    let CommandLineCommand::JoinToken(options) = command_line.command else {
        panic!("expected join-token subcommand");
    };
    assert_eq!(options.ttl_seconds, None);
    assert!(!options.json);
}

#[test]
fn global_flags_apply_after_subcommand() {
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_WHERE_COMMAND,
        TEST_QUERY,
        CLI_SERVER_FLAG,
        TEST_SERVER_URL,
        CLI_TOKEN_FILE_FLAG,
        ALTERNATE_TOKEN_FILE_NAME,
    ])
    .expect("parse global flags");
    assert_eq!(
        command_line.server,
        Some(Url::parse(TEST_SERVER_URL).expect("server URL"))
    );
    assert_eq!(
        command_line.token_file,
        Some(PathBuf::from(ALTERNATE_TOKEN_FILE_NAME))
    );
}

#[test]
fn token_argument_is_rejected() {
    let result = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_TOKEN_FLAG,
        TEST_ADMIN_TOKEN,
        CLI_GRAPH_COMMAND,
    ]);
    assert!(result.is_err());
}

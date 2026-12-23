//! Command line parsing for `otti`.

mod common;

use std::path::PathBuf;

use clap::Parser;
use clap::error::ErrorKind;
use common::constant::*;
use otti_cli::cli::{CommandLine, CommandLineCommand};
use otti_cli::constant::CLI_PROGRAM_NAME;
use otti_test_support::constant::{SYNTHETIC_SERVER_URL, UNSUPPORTED_SERVER_URL};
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
    assert_eq!(options.query.as_deref(), Some(TEST_QUERY));
    assert!(options.metadata.is_empty());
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
fn where_parses_repeated_metadata_filters_without_query() {
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_WHERE_COMMAND,
        CLI_METADATA_FLAG,
        TEST_METADATA_ARGUMENT,
        CLI_METADATA_FLAG,
        TEST_SECOND_METADATA_ARGUMENT,
    ])
    .expect("parse where metadata command");
    let CommandLineCommand::Where(options) = command_line.command else {
        panic!("expected where subcommand");
    };
    assert_eq!(options.query, None);
    assert_eq!(
        options.metadata,
        vec![
            TEST_METADATA_ARGUMENT.to_owned(),
            TEST_SECOND_METADATA_ARGUMENT.to_owned(),
        ]
    );
}

#[test]
fn where_requires_query_or_metadata_filter() {
    let result = CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_WHERE_COMMAND]);
    assert!(result.is_err());
}

#[test]
fn graph_parses_repeated_metadata_filters() {
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_GRAPH_COMMAND,
        CLI_METADATA_FLAG,
        TEST_GRAPH_METADATA_ARGUMENT,
        CLI_METADATA_FLAG,
        TEST_SECOND_METADATA_ARGUMENT,
    ])
    .expect("parse graph metadata command");
    let CommandLineCommand::Graph(options) = command_line.command else {
        panic!("expected graph subcommand");
    };
    assert_eq!(
        options.metadata,
        vec![
            TEST_GRAPH_METADATA_ARGUMENT.to_owned(),
            TEST_SECOND_METADATA_ARGUMENT.to_owned(),
        ]
    );
}

#[test]
fn graph_parses_without_options() {
    let command_line = CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_GRAPH_COMMAND])
        .expect("parse graph command");
    assert!(matches!(command_line.command, CommandLineCommand::Graph(_)));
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
        SYNTHETIC_SERVER_URL,
        CLI_TOKEN_FILE_FLAG,
        ALTERNATE_TOKEN_FILE_NAME,
    ])
    .expect("parse global flags");
    assert_eq!(
        command_line.server,
        Some(Url::parse(SYNTHETIC_SERVER_URL).expect("server URL"))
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

#[test]
fn connect_parses_server_url() {
    let command_line =
        CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_CONNECT_COMMAND, SYNTHETIC_SERVER_URL])
            .expect("parse connect command");
    let CommandLineCommand::Connect(options) = command_line.command else {
        panic!("expected connect subcommand");
    };
    assert_eq!(
        options.url,
        Url::parse(SYNTHETIC_SERVER_URL).expect("server URL")
    );
}

#[test]
fn connect_rejects_unsupported_server_url_scheme() {
    let error = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_CONNECT_COMMAND,
        UNSUPPORTED_SERVER_URL,
    ])
    .expect_err("unsupported connect URL scheme");
    assert_eq!(error.kind(), ErrorKind::ValueValidation);
}

#[test]
fn server_flag_rejects_unsupported_server_url_scheme() {
    let error = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_SERVER_FLAG,
        UNSUPPORTED_SERVER_URL,
        CLI_GRAPH_COMMAND,
    ])
    .expect_err("unsupported server flag URL scheme");
    assert_eq!(error.kind(), ErrorKind::ValueValidation);
}

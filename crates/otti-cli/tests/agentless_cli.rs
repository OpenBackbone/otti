//! Command line parsing for the agentless enroll and refresh commands.

mod common;

use std::path::PathBuf;

use clap::Parser;
use common::constant::*;
use otti_cli::cli::{CommandLine, CommandLineCommand};
use otti_cli::constant::CLI_PROGRAM_NAME;

#[test]
fn enroll_parses_name_inventory_and_json_flag() {
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_ENROLL_COMMAND,
        TEST_NODE_PUBLIC_ID,
        CLI_INVENTORY_FLAG,
        TEST_INVENTORY_FILE_NAME,
        CLI_JSON_FLAG,
    ])
    .expect("parse enroll command");
    let CommandLineCommand::Enroll(options) = command_line.command else {
        panic!("expected enroll subcommand");
    };
    assert_eq!(options.name, TEST_NODE_PUBLIC_ID);
    assert_eq!(options.inventory, PathBuf::from(TEST_INVENTORY_FILE_NAME));
    assert!(options.json);
}

#[test]
fn refresh_parses_named_device() {
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_REFRESH_COMMAND,
        TEST_NODE_PUBLIC_ID,
        CLI_INVENTORY_FLAG,
        TEST_INVENTORY_FILE_NAME,
    ])
    .expect("parse refresh command");
    let CommandLineCommand::Refresh(options) = command_line.command else {
        panic!("expected refresh subcommand");
    };
    assert_eq!(options.name.as_deref(), Some(TEST_NODE_PUBLIC_ID));
    assert!(!options.all);
    assert_eq!(options.inventory, PathBuf::from(TEST_INVENTORY_FILE_NAME));
    assert!(!options.json);
}

#[test]
fn refresh_parses_all_flag() {
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_REFRESH_COMMAND,
        CLI_ALL_FLAG,
        CLI_INVENTORY_FLAG,
        TEST_INVENTORY_FILE_NAME,
        CLI_JSON_FLAG,
    ])
    .expect("parse refresh all");
    let CommandLineCommand::Refresh(options) = command_line.command else {
        panic!("expected refresh subcommand");
    };
    assert_eq!(options.name, None);
    assert!(options.all);
    assert!(options.json);
}

#[test]
fn refresh_requires_name_or_all() {
    let result = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_REFRESH_COMMAND,
        CLI_INVENTORY_FLAG,
        TEST_INVENTORY_FILE_NAME,
    ]);
    assert!(result.is_err());
}

#[test]
fn refresh_rejects_name_and_all_together() {
    let result = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_REFRESH_COMMAND,
        TEST_NODE_PUBLIC_ID,
        CLI_ALL_FLAG,
        CLI_INVENTORY_FLAG,
        TEST_INVENTORY_FILE_NAME,
    ]);
    assert!(result.is_err());
}

#[test]
fn state_dir_flag_parses_globally() {
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_ENROLL_COMMAND,
        TEST_NODE_PUBLIC_ID,
        CLI_INVENTORY_FLAG,
        TEST_INVENTORY_FILE_NAME,
        CLI_STATE_DIR_FLAG,
        ALTERNATE_STATE_DIR,
    ])
    .expect("parse state-dir flag");
    assert_eq!(
        command_line.state_dir,
        Some(PathBuf::from(ALTERNATE_STATE_DIR))
    );
}

#[test]
fn state_dir_defaults_to_none() {
    let command_line =
        CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_GRAPH_COMMAND]).expect("parse graph");
    assert_eq!(command_line.state_dir, None);
}

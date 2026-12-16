//! Command line parsing for `otti-agent`.

mod common;

use std::path::PathBuf;

use clap::Parser;
use common::constant::{CLI_BINARY_NAME, CLI_CONFIG_FILE_NAME, CLI_CONFIG_FLAG};
use otti_agent::cli::CommandLine;

#[test]
fn config_path_is_required() {
    let error = CommandLine::try_parse_from([CLI_BINARY_NAME]).expect_err("missing config");
    assert_eq!(
        error.kind(),
        clap::error::ErrorKind::MissingRequiredArgument
    );
}

#[test]
fn config_path_is_parsed() {
    let command_line =
        CommandLine::try_parse_from([CLI_BINARY_NAME, CLI_CONFIG_FLAG, CLI_CONFIG_FILE_NAME])
            .expect("parse command line");
    assert_eq!(command_line.config, PathBuf::from(CLI_CONFIG_FILE_NAME));
    assert!(CommandLine::try_parse_from([CLI_BINARY_NAME, CLI_CONFIG_FILE_NAME]).is_err());
}

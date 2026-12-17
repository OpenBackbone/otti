#![allow(dead_code)]

//! Shared helpers for the integration tests.

pub mod constant;
pub mod fake_api;
pub mod fake_probe;
pub mod fake_server;

use std::path::{Path, PathBuf};

use clap::Parser;
use otti_api::constant::ADMIN_TOKEN_FILE_NAME;
use otti_cli::cli::CommandLine;
use otti_cli::constant::CLI_PROGRAM_NAME;

use crate::common::constant::{ADMIN_TOKEN_FILE_CONTENT, CLI_SERVER_FLAG, CLI_TOKEN_FILE_FLAG};

/// Writes the synthetic admin token fixture into `directory` and returns its
/// path.
pub fn write_test_token_file(directory: &Path) -> PathBuf {
    let path = directory.join(ADMIN_TOKEN_FILE_NAME);
    std::fs::write(&path, ADMIN_TOKEN_FILE_CONTENT).expect("write token file");
    path
}

/// Parses a command line with the fake server URL, token path and trailing
/// arguments.
pub fn parse_test_command_line(
    server_url: &str,
    token_path: &Path,
    trailing_arguments: &[&str],
) -> CommandLine {
    let mut arguments = vec![
        CLI_PROGRAM_NAME.to_owned(),
        CLI_SERVER_FLAG.to_owned(),
        server_url.to_owned(),
        CLI_TOKEN_FILE_FLAG.to_owned(),
        token_path.to_string_lossy().into_owned(),
    ];
    arguments.extend(
        trailing_arguments
            .iter()
            .map(|argument| (*argument).to_owned()),
    );
    CommandLine::try_parse_from(arguments).expect("parse test command line")
}

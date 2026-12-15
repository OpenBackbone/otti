//! Command line parsing for `serve` and `backup`.

mod common;

use std::path::PathBuf;

use clap::Parser;
use common::constant::{
    BACKUP_FILE_NAME, CLI_BACKUP_COMMAND, CLI_BINARY_NAME, CLI_CONFIG_FILE_NAME, CLI_CONFIG_FLAG,
    CLI_SERVE_COMMAND,
};
use otti_server::cli::{CommandLine, CommandLineCommand};

#[test]
fn backup_takes_path_and_long_config_flag() {
    let command_line = CommandLine::try_parse_from([
        CLI_BINARY_NAME,
        CLI_BACKUP_COMMAND,
        BACKUP_FILE_NAME,
        CLI_CONFIG_FLAG,
        CLI_CONFIG_FILE_NAME,
    ])
    .expect("parse backup command");
    match command_line.command {
        CommandLineCommand::Backup(options) => {
            assert_eq!(options.path, PathBuf::from(BACKUP_FILE_NAME));
            assert_eq!(options.config, Some(PathBuf::from(CLI_CONFIG_FILE_NAME)));
        }
        CommandLineCommand::Serve(_) => panic!("expected backup subcommand"),
    }
}

#[test]
fn serve_has_no_config_by_default() {
    let command_line = CommandLine::try_parse_from([CLI_BINARY_NAME, CLI_SERVE_COMMAND])
        .expect("parse serve command");
    match command_line.command {
        CommandLineCommand::Serve(options) => assert_eq!(options.config, None),
        CommandLineCommand::Backup(_) => panic!("expected serve subcommand"),
    }
}

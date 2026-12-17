//! Binary entry point of `otti`.

use std::io;
use std::process::ExitCode;

use clap::Parser;
use otti_cli::cli::CommandLine;
use otti_cli::command::run_command_line;
use otti_cli::error::{CliError, CommandExitCode};

fn main() -> ExitCode {
    let command_line = CommandLine::parse();
    let mut stdout = io::stdout().lock();
    match run_command_line(command_line, &mut stdout) {
        Ok(()) => ExitCode::from(CommandExitCode::Success.get_code()),
        Err(error) => {
            if !matches!(error, CliError::CheckFailed) {
                eprintln!("{error}");
            }
            ExitCode::from(error.get_exit_code().get_code())
        }
    }
}

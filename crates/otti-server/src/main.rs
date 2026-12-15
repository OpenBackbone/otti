//! Binary entry point of `otti-server`.

use std::process::ExitCode;

use clap::Parser;
use otti_server::cli::{CommandLine, run_command_line};

#[tokio::main]
async fn main() -> ExitCode {
    let command_line = CommandLine::parse();
    match run_command_line(command_line).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

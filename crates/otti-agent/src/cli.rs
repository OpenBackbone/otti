//! Command line of `otti-agent`.

use std::path::PathBuf;

use clap::Parser;

use crate::error::AgentError;

/// Command line of `otti-agent`.
#[derive(Debug, Parser)]
#[command(version)]
pub struct CommandLine {
    /// Path of the YAML configuration file.
    #[arg(long)]
    pub config: PathBuf,
}

/// Loads the configuration and runs the agent.
pub async fn run_command_line(command_line: CommandLine) -> Result<(), AgentError> {
    let _ = command_line;
    todo!()
}

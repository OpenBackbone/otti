//! Command line of `otti-agent`.

use std::path::PathBuf;

use clap::Parser;

use crate::agent::run_agent;
use crate::config::load_agent_config;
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
    let config = load_agent_config(&command_line.config)?;
    run_agent(config).await
}

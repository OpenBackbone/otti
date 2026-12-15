//! Command line of `otti-server`.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

use crate::bootstrap::BootstrapError;
use crate::config::{ConfigError, load_server_config};
use crate::constant::DATABASE_MISSING_MESSAGE;
use crate::server::{backup_database, serve_server};
use otti_core::store::StoreError;

/// Command line of `otti-server`.
#[derive(Debug, Parser)]
#[command(version)]
pub struct CommandLine {
    /// Subcommand to run.
    #[command(subcommand)]
    pub command: CommandLineCommand,
}

/// Subcommand selected on the command line.
#[derive(Debug, Subcommand)]
pub enum CommandLineCommand {
    /// Runs the HTTP server.
    Serve(ServeOptions),
    /// Writes a consistent backup of the database to a path.
    Backup(BackupOptions),
}

/// Options of the `serve` subcommand.
#[derive(Debug, Args)]
pub struct ServeOptions {
    /// Path of the YAML configuration file; defaults apply when it is absent.
    #[arg(long)]
    pub config: Option<PathBuf>,
}

/// Arguments of the `backup` subcommand.
#[derive(Debug, Args)]
pub struct BackupOptions {
    /// Destination path of the backup file.
    pub path: PathBuf,
    /// Path of the YAML configuration file; defaults apply when it is absent.
    #[arg(long)]
    pub config: Option<PathBuf>,
}

/// A subcommand failure.
#[derive(Debug, thiserror::Error)]
pub enum CommandLineError {
    /// The configuration could not be loaded.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// A store operation failed.
    #[error(transparent)]
    Store(#[from] StoreError),
    /// The bootstrap admin token file could not be prepared.
    #[error(transparent)]
    Bootstrap(#[from] BootstrapError),
    /// An I/O operation failed.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// The database file to back up does not exist.
    #[error("{}: {}", DATABASE_MISSING_MESSAGE, .0.display())]
    DatabaseMissing(PathBuf),
}

/// Runs the selected subcommand.
pub async fn run_command_line(command_line: CommandLine) -> Result<(), CommandLineError> {
    match command_line.command {
        CommandLineCommand::Serve(options) => {
            let config = load_server_config(options.config.as_deref())?;
            serve_server(config).await
        }
        CommandLineCommand::Backup(options) => {
            let config = load_server_config(options.config.as_deref())?;
            backup_database(&config, &options.path)
        }
    }
}

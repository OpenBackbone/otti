//! Running the HTTP server and backing up its database.

use std::path::Path;

use crate::cli::CommandLineError;
use crate::config::ServerConfig;

/// Runs the HTTP server until ctrl-c or SIGTERM and shuts down gracefully.
pub async fn serve_server(config: ServerConfig) -> Result<(), CommandLineError> {
    let _ = config;
    todo!()
}

/// Writes a consistent backup of the database in the configured state
/// directory to `target_path`.
pub fn backup_database(config: &ServerConfig, target_path: &Path) -> Result<(), CommandLineError> {
    let _ = (config, target_path);
    todo!()
}

/// Resolves on the first ctrl-c or SIGTERM received by the process.
pub async fn wait_for_shutdown_signal() {
    todo!()
}

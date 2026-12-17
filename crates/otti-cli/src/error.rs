//! CLI errors and process exit codes.

use crate::api::ApiError;
use crate::config::{ConfigError, TokenError};

/// Process exit code category of a CLI invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandExitCode {
    /// The command succeeded.
    Success,
    /// The command reached the server but the domain outcome is not a success.
    Domain,
    /// The command line, configuration, connection, auth or server failed.
    Failure,
}

impl CommandExitCode {
    /// Returns the numeric process exit code for this category.
    pub fn get_code(self) -> u8 {
        let _ = self;
        todo!()
    }
}

/// A failure of a CLI invocation.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    /// Resolving the server URL or token file path failed.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// Reading the bearer token file failed.
    #[error(transparent)]
    Token(#[from] TokenError),
    /// An API request failed or the server reported a problem.
    #[error(transparent)]
    Api(#[from] ApiError),
    /// The node lookup matched no node.
    #[error("no node matches query {query:?}")]
    NoMatch {
        /// Query that matched nothing.
        query: String,
    },
    /// Writing command output failed.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl CliError {
    /// Returns the exit code category for this failure.
    pub fn get_exit_code(&self) -> CommandExitCode {
        let _ = self;
        todo!()
    }
}

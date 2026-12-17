//! CLI errors and process exit codes.

use crate::api::{ApiError, ProblemClass, classify_problem};
use std::path::PathBuf;

use crate::config::{ConfigError, TokenError};
use crate::constant::{EXIT_CODE_DOMAIN, EXIT_CODE_FAILURE, EXIT_CODE_SUCCESS};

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
        match self {
            CommandExitCode::Success => EXIT_CODE_SUCCESS,
            CommandExitCode::Domain => EXIT_CODE_DOMAIN,
            CommandExitCode::Failure => EXIT_CODE_FAILURE,
        }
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
    /// The label check found at least one error-severity violation.
    #[error("label check found error-severity violations")]
    CheckFailed,
    /// The command input was malformed or incomplete.
    #[error("{0}")]
    Usage(String),
    /// Reading a candidate labels file failed.
    #[error("cannot read labels file {path}: {source}")]
    LabelsFile {
        /// Path of the unreadable labels file.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// Writing command output or serializing output failed.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl CliError {
    /// Returns the exit code category for this failure.
    pub fn get_exit_code(&self) -> CommandExitCode {
        match self {
            CliError::NoMatch { .. } | CliError::CheckFailed => CommandExitCode::Domain,
            CliError::Api(ApiError::Problem(problem))
                if classify_problem(problem) == ProblemClass::Domain =>
            {
                CommandExitCode::Domain
            }
            _ => CommandExitCode::Failure,
        }
    }
}

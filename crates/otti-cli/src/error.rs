//! CLI errors and process exit codes.

use std::path::PathBuf;

use crate::agentless::AgentlessError;
use crate::api::{ApiError, ProblemClass, classify_problem};

use crate::config::{ConfigError, TokenError};
use crate::constant::{
    DISCOVER_FAILED_MESSAGE, EXIT_CODE_CONFLICT, EXIT_CODE_DOMAIN, EXIT_CODE_FAILURE,
    EXIT_CODE_SUCCESS, NO_MATCH_METADATA_MESSAGE_PREFIX, NO_MATCH_QUERY_AND_METADATA_SEPARATOR,
    NO_MATCH_QUERY_MESSAGE_PREFIX,
};

/// Process exit code category of a CLI invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandExitCode {
    /// The command succeeded.
    Success,
    /// The command reached the server but the domain outcome is not a success.
    Domain,
    /// A change conflicts with open changes and was not overridden.
    Conflict,
    /// The command line, configuration, connection, auth or server failed.
    Failure,
}

impl CommandExitCode {
    /// Returns the numeric process exit code for this category.
    pub fn get_code(self) -> u8 {
        match self {
            CommandExitCode::Success => EXIT_CODE_SUCCESS,
            CommandExitCode::Domain => EXIT_CODE_DOMAIN,
            CommandExitCode::Conflict => EXIT_CODE_CONFLICT,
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
    /// An agentless enrollment or refresh flow failed.
    #[error(transparent)]
    Agentless(#[from] AgentlessError),
    /// The node lookup matched no node.
    #[error("{}{query:?}", NO_MATCH_QUERY_MESSAGE_PREFIX)]
    NoMatch {
        /// Query that matched nothing.
        query: String,
    },
    /// The metadata-filtered node lookup matched no node.
    #[error("{}{filters}", NO_MATCH_METADATA_MESSAGE_PREFIX)]
    NoMatchMetadata {
        /// Metadata filters that matched nothing, formatted as `key=value`.
        filters: String,
    },
    /// The query and metadata-filtered node lookup matched no node.
    #[error(
        "{}{query:?}{}{filters}",
        NO_MATCH_QUERY_MESSAGE_PREFIX,
        NO_MATCH_QUERY_AND_METADATA_SEPARATOR
    )]
    NoMatchQueryAndMetadata {
        /// Query that matched nothing.
        query: String,
        /// Metadata filters that matched nothing, formatted as `key=value`.
        filters: String,
    },
    /// One or more devices failed during an all-device refresh.
    #[error("{failed} device(s) failed to refresh")]
    RefreshFailed {
        /// Number of devices that failed.
        failed: usize,
    },
    /// Neither exactly one device name nor `--all` was selected for refresh.
    #[error("refresh requires exactly one device name or --all")]
    InvalidRefreshSelection,
    /// The label check found at least one error-severity violation.
    #[error("label check found error-severity violations")]
    CheckFailed,
    /// Every host network discovery source failed.
    #[error("{}", DISCOVER_FAILED_MESSAGE)]
    DiscoverFailed,
    /// The command input was malformed or incomplete.
    #[error("{0}")]
    Usage(String),
    /// Formatting a timestamp for output failed.
    #[error("failed to format timestamp: {0}")]
    TimestampFormat(String),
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
            CliError::NoMatch { .. }
            | CliError::NoMatchMetadata { .. }
            | CliError::NoMatchQueryAndMetadata { .. }
            | CliError::CheckFailed
            | CliError::DiscoverFailed => CommandExitCode::Domain,
            CliError::Api(ApiError::Problem(problem))
                if classify_problem(problem) == ProblemClass::Domain =>
            {
                CommandExitCode::Domain
            }
            CliError::Api(ApiError::Problem(problem))
                if classify_problem(problem) == ProblemClass::Conflict =>
            {
                CommandExitCode::Conflict
            }
            CliError::Config(ConfigError::MissingConnection) => CommandExitCode::Failure,
            _ => CommandExitCode::Failure,
        }
    }
}

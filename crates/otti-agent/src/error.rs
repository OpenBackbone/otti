//! Errors returned by the agent.

use std::path::PathBuf;

use crate::api::ApiError;
use crate::config::ConfigError;
use crate::identity::IdentityError;
use crate::state::StateError;

/// A failure running the agent.
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    /// The configuration could not be loaded or is invalid.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// Agent state or token storage failed.
    #[error(transparent)]
    State(#[from] StateError),
    /// The agent identity could not be resolved.
    #[error(transparent)]
    Identity(#[from] IdentityError),
    /// No stored collect token exists and the config has no join token.
    #[error("missing collect token: set join_token or store a token at {0}")]
    MissingCollectToken(PathBuf),
    /// The join response named a reporter other than the local identity.
    #[error("joined reporter {got} does not match local reporter {expected}")]
    ReporterIdMismatch {
        /// Reporter ID derived from the local machine identity.
        expected: String,
        /// Reporter ID returned by the server's join response.
        got: String,
    },
    /// An API request failed.
    #[error(transparent)]
    Api(#[from] ApiError),
    /// A local I/O operation failed.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// A shutdown signal listener could not be registered.
    #[error("failed to listen for a shutdown signal: {source}")]
    Signal {
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
}

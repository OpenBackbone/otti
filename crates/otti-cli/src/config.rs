//! CLI configuration and bearer token resolution.

use std::path::{Path, PathBuf};

use url::Url;

use crate::cli::CommandLine;

/// Resolved server URL and token file path for one CLI invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliConfig {
    /// Base URL of the Otti server.
    pub server_url: Url,
    /// Path of the file holding the admin bearer token.
    pub token_file: PathBuf,
}

/// Errors resolving CLI settings from flags, environment and defaults.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The server URL value could not be parsed.
    #[error("invalid server URL {value:?}: {source}")]
    InvalidServerUrl {
        /// The invalid server URL text.
        value: String,
        /// The underlying URL parse error.
        #[source]
        source: url::ParseError,
    },
    /// The server URL uses a scheme other than HTTP or HTTPS.
    #[error("server URL {value:?} must use http or https")]
    UnsupportedServerUrlScheme {
        /// The server URL text with the unsupported scheme.
        value: String,
    },
    /// The operating system failed to report a home directory.
    #[error("cannot locate the state directory: {0}")]
    StateDirectory(#[from] etcetera::HomeDirError),
    /// The operating system provides no state directory.
    #[error("the operating system provides no state directory")]
    NoStateDirectory,
}

/// Errors reading the bearer token file.
#[derive(Debug, thiserror::Error)]
pub enum TokenError {
    /// The token file does not exist.
    #[error("token file {path} is missing")]
    Missing {
        /// Path of the missing token file.
        path: PathBuf,
    },
    /// The token file could not be read.
    #[error("cannot read token file {path}: {source}")]
    Read {
        /// Path of the unreadable token file.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The token file is empty or whitespace-only.
    #[error("token file {path} is empty")]
    Empty {
        /// Path of the empty token file.
        path: PathBuf,
    },
}

/// Resolves server URL and token file path from flags, environment and
/// defaults.
pub fn resolve_config(command_line: &CommandLine) -> Result<CliConfig, ConfigError> {
    let _ = command_line;
    todo!()
}

/// Reads and trims the bearer token from `token_file`.
pub fn load_token(token_file: &Path) -> Result<String, TokenError> {
    let _ = token_file;
    todo!()
}

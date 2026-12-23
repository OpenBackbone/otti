//! CLI configuration and bearer token resolution.

use std::path::{Path, PathBuf};

use etcetera::{AppStrategy, AppStrategyArgs, choose_app_strategy};
use otti_api::constant::{ADMIN_TOKEN_FILE_NAME, APP_AUTHOR, APP_NAME, APP_TOP_LEVEL_DOMAIN};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::cli::CommandLine;
use crate::constant::{
    DEFAULT_SERVER_URL, ENV_SERVER_URL, ENV_STATE_DIR, ENV_TOKEN_FILE, HTTP_SCHEME, HTTPS_SCHEME,
    MISSING_SERVER_CONFIG_MESSAGE, MISSING_TOKEN_FILE_CONFIG_MESSAGE,
};

/// Resolved server URL and token file path for one CLI invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliConfig {
    /// Base URL of the Otti server.
    pub server_url: Url,
    /// Path of the file holding the admin bearer token.
    pub token_file: PathBuf,
    /// Directory holding proxy collect tokens and weak identities.
    pub state_dir: PathBuf,
}

/// Contents of the CLI configuration file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigFile {
    /// Format version of the CLI configuration file.
    pub format: u32,
    /// Base URL of the Otti server.
    pub server: Option<String>,
    /// Path of the file holding the bearer token.
    pub token_file: Option<PathBuf>,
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
    /// No server URL is configured in flags, environment or the config file.
    #[error("{}", MISSING_SERVER_CONFIG_MESSAGE)]
    MissingServer,
    /// No token file is configured in flags, environment or the config file.
    #[error("{}", MISSING_TOKEN_FILE_CONFIG_MESSAGE)]
    MissingTokenFile,
    /// The config file could not be read.
    #[error("cannot read config file {path}: {source}")]
    ConfigRead {
        /// Path of the unreadable config file.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The config file is not valid YAML for the CLI config schema.
    #[error("cannot parse config file {path}: {source}")]
    ConfigParse {
        /// Path of the invalid config file.
        path: PathBuf,
        /// The underlying YAML error.
        #[source]
        source: Box<otti_api::YamlError>,
    },
    /// The config file declares a format version the CLI does not support.
    #[error("config file {path} has unsupported format {format}")]
    UnsupportedConfigFormat {
        /// Path of the config file.
        path: PathBuf,
        /// The format version found in the file.
        format: u32,
    },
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
    /// The token file contains whitespace inside the token.
    #[error("token file {path} contains whitespace inside the token")]
    ContainsWhitespace {
        /// Path of the token file with internal whitespace.
        path: PathBuf,
    },
}

/// Resolves server URL and token file path from flags, environment and
/// defaults.
pub fn resolve_config(command_line: &CommandLine) -> Result<CliConfig, ConfigError> {
    resolve_config_with_environment(command_line, &get_process_environment_variable)
}

/// Resolves settings with a caller-supplied environment lookup.
pub fn resolve_config_with_environment(
    command_line: &CommandLine,
    get_environment_variable: &dyn Fn(&str) -> Option<String>,
) -> Result<CliConfig, ConfigError> {
    let server_url = resolve_server_url(command_line, get_environment_variable)?;
    let token_file = resolve_token_file(command_line, get_environment_variable)?;
    let state_dir = resolve_state_dir(command_line, get_environment_variable)?;
    Ok(CliConfig {
        server_url,
        token_file,
        state_dir,
    })
}

/// Resolves settings with caller-supplied environment and default config path
/// lookups.
pub fn resolve_config_with_environment_and_config_file_path(
    _command_line: &CommandLine,
    _get_environment_variable: &dyn Fn(&str) -> Option<String>,
    _get_default_config_file_path: &dyn Fn() -> Result<PathBuf, ConfigError>,
) -> Result<CliConfig, ConfigError> {
    todo!()
}

/// Reads and validates the CLI configuration file at `path`.
pub fn load_config_file(_path: &Path) -> Result<ConfigFile, ConfigError> {
    todo!()
}

/// Returns the default CLI configuration file path in the user's config
/// directory.
pub fn get_default_config_file_path() -> Result<PathBuf, ConfigError> {
    todo!()
}

/// Reads and trims the bearer token from `token_file`.
pub fn load_token(token_file: &Path) -> Result<String, TokenError> {
    let contents = match std::fs::read_to_string(token_file) {
        Ok(contents) => contents,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
            return Err(TokenError::Missing {
                path: token_file.to_path_buf(),
            });
        }
        Err(source) => {
            return Err(TokenError::Read {
                path: token_file.to_path_buf(),
                source,
            });
        }
    };
    let token = contents.trim();
    if token.is_empty() {
        return Err(TokenError::Empty {
            path: token_file.to_path_buf(),
        });
    }
    if token.chars().any(char::is_whitespace) {
        return Err(TokenError::ContainsWhitespace {
            path: token_file.to_path_buf(),
        });
    }
    Ok(token.to_owned())
}

pub(crate) fn get_process_environment_variable(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn resolve_server_url(
    command_line: &CommandLine,
    get_environment_variable: &dyn Fn(&str) -> Option<String>,
) -> Result<Url, ConfigError> {
    if let Some(server_url) = &command_line.server {
        let value = server_url.to_string();
        return validate_server_url_scheme(server_url.clone(), &value);
    }
    match get_environment_variable(ENV_SERVER_URL) {
        Some(value) => parse_server_url(&value),
        None => parse_server_url(DEFAULT_SERVER_URL),
    }
}

fn resolve_token_file(
    command_line: &CommandLine,
    get_environment_variable: &dyn Fn(&str) -> Option<String>,
) -> Result<PathBuf, ConfigError> {
    if let Some(token_file) = &command_line.token_file {
        return Ok(token_file.clone());
    }
    match get_environment_variable(ENV_TOKEN_FILE) {
        Some(value) => Ok(PathBuf::from(value)),
        None => get_default_token_file_path(),
    }
}

fn resolve_state_dir(
    command_line: &CommandLine,
    get_environment_variable: &dyn Fn(&str) -> Option<String>,
) -> Result<PathBuf, ConfigError> {
    if let Some(state_dir) = &command_line.state_dir {
        return Ok(state_dir.clone());
    }
    match get_environment_variable(ENV_STATE_DIR) {
        Some(value) => Ok(PathBuf::from(value)),
        None => get_default_state_directory(),
    }
}

fn parse_server_url(value: &str) -> Result<Url, ConfigError> {
    let url = Url::parse(value).map_err(|source| ConfigError::InvalidServerUrl {
        value: value.to_owned(),
        source,
    })?;
    validate_server_url_scheme(url, value)
}

fn validate_server_url_scheme(url: Url, value: &str) -> Result<Url, ConfigError> {
    match url.scheme() {
        HTTP_SCHEME | HTTPS_SCHEME => Ok(url),
        _ => Err(ConfigError::UnsupportedServerUrlScheme {
            value: value.to_owned(),
        }),
    }
}

fn get_default_token_file_path() -> Result<PathBuf, ConfigError> {
    Ok(get_default_state_directory()?.join(ADMIN_TOKEN_FILE_NAME))
}

fn get_default_state_directory() -> Result<PathBuf, ConfigError> {
    let strategy_args = AppStrategyArgs {
        top_level_domain: APP_TOP_LEVEL_DOMAIN.to_owned(),
        author: APP_AUTHOR.to_owned(),
        app_name: APP_NAME.to_owned(),
    };
    let strategy = choose_app_strategy(strategy_args)?;
    strategy.state_dir().ok_or(ConfigError::NoStateDirectory)
}

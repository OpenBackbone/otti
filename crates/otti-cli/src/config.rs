//! CLI configuration and bearer token resolution.

use std::path::{Path, PathBuf};

use otti_api::constant::APP_NAME;
use otti_api::{
    HomeDirError, ServerUrlError, YamlConfigError, get_app_directories, parse_server_url,
    parse_versioned_yaml,
};
use otti_shared::private_file::{TokenFileError, read_token_file as read_shared_token_file};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::cli::CommandLine;
use crate::constant::{
    CLI_CONFIG_FORMAT, CONFIG_FILE_NAME, ENV_CONFIG_FILE, ENV_SERVER_URL, ENV_STATE_DIR,
    ENV_TOKEN_FILE, MISSING_CONNECTION_MESSAGE,
};
use crate::error::CliError;

/// Resolved server URL, optional token file path and state directory for one
/// CLI invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliConfig {
    /// Base URL of the Otti server.
    pub server_url: Url,
    /// Path of the file holding the bearer token, when configured.
    pub token_file: Option<PathBuf>,
    /// Directory holding proxy collect tokens and weak identities.
    pub state_dir: PathBuf,
}

impl CliConfig {
    /// Loads the bearer token, or reports that no token file is configured.
    pub fn load_token(&self) -> Result<String, CliError> {
        let Some(token_file) = self.token_file.as_deref() else {
            return Err(ConfigError::MissingConnection.into());
        };
        Ok(read_token_file(token_file)?)
    }
}

/// Contents of the CLI configuration file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigFile {
    /// Format version of the CLI configuration file.
    pub format: u32,
    /// Base URL of the Otti server.
    pub server: Option<String>,
    /// Path of the file holding the bearer token.
    pub token_file: Option<PathBuf>,
}

/// Errors resolving CLI settings from flags, environment and config file.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The server URL value could not be parsed or uses an unsupported scheme.
    #[error(transparent)]
    ServerUrl(#[from] ServerUrlError),
    /// The operating system failed to report a home directory.
    #[error("cannot locate the state directory: {0}")]
    StateDirectory(#[from] HomeDirError),
    /// The operating system failed to report the config directory.
    #[error("cannot locate the config directory: {0}")]
    ConfigDirectory(HomeDirError),
    /// The operating system provides no state directory.
    #[error("the operating system provides no state directory")]
    NoStateDirectory,
    /// No Otti server or required token file is configured in flags,
    /// environment or the config file.
    #[error("{}", MISSING_CONNECTION_MESSAGE)]
    MissingConnection,
    /// The config file could not be read.
    #[error("cannot read config file {path}: {source}")]
    ConfigRead {
        /// Path of the unreadable config file.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The config file is not valid YAML for the CLI config schema or declares
    /// an unsupported format.
    #[error("cannot parse config file {path}: {source}")]
    ConfigParse {
        /// Path of the invalid config file.
        path: PathBuf,
        /// The shared YAML parse or format error.
        #[source]
        source: Box<YamlConfigError>,
    },
    /// Writing the config file failed.
    #[error("cannot write config file {path}: {source}")]
    ConfigWrite {
        /// Path of the unwritable config file.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// Serializing the config file failed.
    #[error("cannot serialize config file: {0}")]
    ConfigSerialize(#[from] otti_api::YamlSerializeError),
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

/// Loaded CLI configuration file and the path it was read from.
struct LoadedConfigFile {
    /// Path of the configuration file.
    path: PathBuf,
    /// Parsed configuration file values.
    file: ConfigFile,
}

/// Resolves server URL and token file path from flags, environment and the
/// configuration file.
pub fn resolve_config(command_line: &CommandLine) -> Result<CliConfig, ConfigError> {
    resolve_config_with_environment(command_line, &get_process_environment_variable)
}

/// Resolves settings with a caller-supplied environment lookup.
pub fn resolve_config_with_environment(
    command_line: &CommandLine,
    get_environment_variable: &dyn Fn(&str) -> Option<String>,
) -> Result<CliConfig, ConfigError> {
    let server_url = resolve_configured_server_url(command_line, get_environment_variable)?;
    let token_file = resolve_configured_token_file(command_line, get_environment_variable);
    let state_dir = resolve_state_dir(command_line, get_environment_variable)?;
    let loaded_config = match (server_url.is_some(), token_file.is_some()) {
        (true, true) => None,
        _ => load_config_file_setting(get_environment_variable)?,
    };
    let server_url = resolve_server_url(server_url, loaded_config.as_ref())?;
    let token_file = resolve_token_file(token_file, loaded_config.as_ref());
    Ok(CliConfig {
        server_url,
        token_file,
        state_dir,
    })
}

/// Reads and validates the CLI configuration file at `path`.
fn load_config_file(path: &Path) -> Result<ConfigFile, ConfigError> {
    let yaml = std::fs::read_to_string(path).map_err(|source| ConfigError::ConfigRead {
        path: path.to_path_buf(),
        source,
    })?;
    parse_versioned_yaml(&yaml, CLI_CONFIG_FORMAT).map_err(|source| ConfigError::ConfigParse {
        path: path.to_path_buf(),
        source: Box::new(source),
    })
}

/// Returns the CLI configuration file path from the environment or the user's
/// config directory.
pub(crate) fn get_config_file_path(
    get_environment_variable: &dyn Fn(&str) -> Option<String>,
) -> Result<PathBuf, ConfigError> {
    match get_environment_variable(ENV_CONFIG_FILE) {
        Some(value) => Ok(PathBuf::from(value)),
        None => get_default_config_file_path(),
    }
}

/// Returns the default CLI configuration file path in the user's config
/// directory.
fn get_default_config_file_path() -> Result<PathBuf, ConfigError> {
    let directories = get_app_directories(APP_NAME).map_err(ConfigError::ConfigDirectory)?;
    Ok(directories.config_dir.join(CONFIG_FILE_NAME))
}

/// Reads and trims the bearer token from `token_file`.
pub fn read_token_file(token_file: &Path) -> Result<String, TokenError> {
    match read_shared_token_file(token_file) {
        Ok(token) => Ok(token),
        Err(TokenFileError::Io { source, .. }) if source.kind() == std::io::ErrorKind::NotFound => {
            Err(TokenError::Missing {
                path: token_file.to_path_buf(),
            })
        }
        Err(TokenFileError::Io { source, .. }) => Err(TokenError::Read {
            path: token_file.to_path_buf(),
            source,
        }),
        Err(TokenFileError::Empty { .. }) => Err(TokenError::Empty {
            path: token_file.to_path_buf(),
        }),
        Err(TokenFileError::ContainsWhitespace { .. }) => Err(TokenError::ContainsWhitespace {
            path: token_file.to_path_buf(),
        }),
    }
}

pub(crate) fn get_process_environment_variable(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn resolve_configured_server_url(
    command_line: &CommandLine,
    get_environment_variable: &dyn Fn(&str) -> Option<String>,
) -> Result<Option<Url>, ConfigError> {
    if let Some(server_url) = &command_line.server {
        return Ok(Some(server_url.clone()));
    }
    match get_environment_variable(ENV_SERVER_URL) {
        Some(value) => parse_server_url(&value)
            .map(Some)
            .map_err(ConfigError::from),
        None => Ok(None),
    }
}

fn resolve_configured_token_file(
    command_line: &CommandLine,
    get_environment_variable: &dyn Fn(&str) -> Option<String>,
) -> Option<PathBuf> {
    if let Some(token_file) = &command_line.token_file {
        return Some(token_file.clone());
    }
    get_environment_variable(ENV_TOKEN_FILE).map(PathBuf::from)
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
        None => get_app_directories(APP_NAME)?
            .state_dir
            .ok_or(ConfigError::NoStateDirectory),
    }
}

fn load_config_file_setting(
    get_environment_variable: &dyn Fn(&str) -> Option<String>,
) -> Result<Option<LoadedConfigFile>, ConfigError> {
    let uses_default_path = get_environment_variable(ENV_CONFIG_FILE).is_none();
    let path = get_config_file_path(get_environment_variable)?;
    match load_config_file(&path) {
        Ok(file) => Ok(Some(LoadedConfigFile { path, file })),
        Err(ConfigError::ConfigRead { source, .. })
            if source.kind() == std::io::ErrorKind::NotFound && uses_default_path =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn resolve_server_url(
    configured: Option<Url>,
    loaded_config: Option<&LoadedConfigFile>,
) -> Result<Url, ConfigError> {
    if let Some(server_url) = configured {
        return Ok(server_url);
    }
    let Some(server_url) = loaded_config.and_then(|loaded| loaded.file.server.as_deref()) else {
        return Err(ConfigError::MissingConnection);
    };
    parse_server_url(server_url).map_err(ConfigError::from)
}

fn resolve_token_file(
    configured: Option<PathBuf>,
    loaded_config: Option<&LoadedConfigFile>,
) -> Option<PathBuf> {
    if let Some(token_file) = configured {
        return Some(token_file);
    }
    let loaded = loaded_config?;
    let token_file = loaded.file.token_file.as_ref()?;
    let Some(config_dir) = loaded.path.parent() else {
        return Some(token_file.clone());
    };
    Some(config_dir.join(token_file))
}

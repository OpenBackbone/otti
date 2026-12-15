//! YAML server configuration and its defaults.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use etcetera::{AppStrategy, AppStrategyArgs, choose_app_strategy};
use otti_core::config::Config;
use serde::{Deserialize, Serialize};

use crate::constant::{
    APP_AUTHOR, APP_NAME, APP_TOP_LEVEL_DOMAIN, DEFAULT_BIND_ADDRESS,
    DEFAULT_BIND_ADDRESS_ERROR_MESSAGE, DEFAULT_MAX_REQUEST_BODY_BYTES, SERVER_CONFIG_FORMAT,
};

/// Server configuration after defaults are resolved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServerConfig {
    /// Configuration format, [`crate::constant::SERVER_CONFIG_FORMAT`].
    pub format: u32,
    /// Address the HTTP server binds to.
    pub bind_address: SocketAddr,
    /// Directory holding the database and other server state.
    pub state_dir: PathBuf,
    /// Core liveness and rule configuration.
    pub core: Config,
    /// Largest request body the server accepts, in bytes.
    pub max_request_body_bytes: usize,
}

/// Server configuration exactly as written in the YAML file, before defaults.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ServerConfigFile {
    format: u32,
    bind_address: Option<SocketAddr>,
    state_dir: Option<PathBuf>,
    core: Option<Config>,
    max_request_body_bytes: Option<usize>,
}

/// Errors loading or parsing the server configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// Reading the config file failed.
    #[error("cannot read config file {path}: {source}")]
    Read {
        /// The config path that could not be read.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The YAML text did not match the server config schema.
    #[error("invalid server config: {0}")]
    Parse(#[from] serde_saphyr::Error),
    /// The config file declared a format this binary does not support.
    #[error("unsupported server config format {got} (expected {expected})")]
    UnsupportedFormat {
        /// The `format` value found in the file.
        got: u32,
        /// The only config format this binary accepts.
        expected: u32,
    },
    /// The operating system failed to report a home directory.
    #[error("cannot locate the state directory: {0}")]
    StateDirectory(#[from] etcetera::HomeDirError),
    /// The operating system provides no state directory.
    #[error("the operating system provides no state directory")]
    NoStateDirectory,
}

/// Loads the server configuration from `yaml`, resolving absent fields from
/// the defaults.
pub fn parse_server_config(yaml: &str) -> Result<ServerConfig, ConfigError> {
    let file: ServerConfigFile = serde_saphyr::from_str(yaml)?;
    if file.format != SERVER_CONFIG_FORMAT {
        return Err(ConfigError::UnsupportedFormat {
            got: file.format,
            expected: SERVER_CONFIG_FORMAT,
        });
    }
    let state_dir = match file.state_dir {
        Some(state_dir) => state_dir,
        None => get_default_state_directory()?,
    };
    Ok(ServerConfig {
        format: file.format,
        bind_address: file.bind_address.unwrap_or_else(get_default_bind_address),
        state_dir,
        core: file.core.unwrap_or_default(),
        max_request_body_bytes: file
            .max_request_body_bytes
            .unwrap_or(DEFAULT_MAX_REQUEST_BODY_BYTES),
    })
}

/// Loads the server configuration from `path`; a `None` path or a missing file
/// yields the default configuration.
pub fn load_server_config(path: Option<&Path>) -> Result<ServerConfig, ConfigError> {
    let Some(path) = path else {
        return build_default_server_config();
    };
    let yaml = match std::fs::read_to_string(path) {
        Ok(yaml) => yaml,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return build_default_server_config();
        }
        Err(source) => {
            return Err(ConfigError::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    parse_server_config(&yaml)
}

/// Builds the default server configuration, including the OS state directory.
pub fn build_default_server_config() -> Result<ServerConfig, ConfigError> {
    Ok(ServerConfig {
        format: SERVER_CONFIG_FORMAT,
        bind_address: get_default_bind_address(),
        state_dir: get_default_state_directory()?,
        core: Config::default(),
        max_request_body_bytes: DEFAULT_MAX_REQUEST_BODY_BYTES,
    })
}

/// Parses the default loopback bind address constant.
fn get_default_bind_address() -> SocketAddr {
    DEFAULT_BIND_ADDRESS
        .parse()
        .expect(DEFAULT_BIND_ADDRESS_ERROR_MESSAGE)
}

/// Resolves the OS state directory for the Otti application.
fn get_default_state_directory() -> Result<PathBuf, ConfigError> {
    let strategy_args = AppStrategyArgs {
        top_level_domain: APP_TOP_LEVEL_DOMAIN.to_owned(),
        author: APP_AUTHOR.to_owned(),
        app_name: APP_NAME.to_owned(),
    };
    let strategy = choose_app_strategy(strategy_args)?;
    strategy.state_dir().ok_or(ConfigError::NoStateDirectory)
}

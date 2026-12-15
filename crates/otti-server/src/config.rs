//! YAML server configuration and its defaults.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use otti_core::config::Config;
use serde::{Deserialize, Serialize};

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
// Fields are read by parse_server_config once its stub is implemented.
#[allow(dead_code)]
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
    let _: Result<ServerConfigFile, serde_saphyr::Error> = serde_saphyr::from_str(yaml);
    todo!()
}

/// Loads the server configuration from `path`; a `None` path or a missing file
/// yields the default configuration.
pub fn load_server_config(path: Option<&Path>) -> Result<ServerConfig, ConfigError> {
    let _ = path;
    todo!()
}

/// Builds the default server configuration, including the OS state directory.
pub fn build_default_server_config() -> Result<ServerConfig, ConfigError> {
    todo!()
}

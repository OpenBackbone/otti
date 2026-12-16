//! Agent YAML configuration and its defaults.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use url::Url;

/// Kind of the machine the agent reports as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    /// A physical machine.
    #[default]
    Machine,
    /// A virtual machine.
    Vm,
}

impl AgentKind {
    /// Returns the API node kind of this agent kind.
    pub fn get_node_kind(&self) -> &'static str {
        todo!()
    }
}

/// One native service configured on the agent's host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NativeServiceConfig {
    /// Service name reported as the node name and child key suffix.
    pub name: String,
    /// `io.otti.*` labels of the service node.
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
}

/// Agent configuration exactly as written in the YAML file, before defaults.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AgentConfigFile {
    /// Configuration format; must be 1.
    pub format: u32,
    /// Base URL of the Otti server.
    pub server_url: String,
    /// Name of the self subject node; defaults to the system host name.
    pub name: Option<String>,
    /// Kind of the self subject node; defaults to `machine`.
    pub kind: Option<AgentKind>,
    /// Directory holding the collect token and persisted weak identity.
    pub state_dir: Option<PathBuf>,
    /// Single-use join token exchanged on first start.
    pub join_token: Option<String>,
    /// `io.otti.*` labels of the self subject node.
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
    /// Native services observed on the host.
    #[serde(default)]
    pub native_services: Vec<NativeServiceConfig>,
    /// Interval between heartbeats, in seconds; defaults to 15.
    #[schemars(range(min = 1))]
    pub heartbeat_interval_seconds: Option<u32>,
    /// Interval between full snapshots, in seconds; defaults to 300.
    #[schemars(range(min = 1))]
    pub snapshot_interval_seconds: Option<u32>,
}

/// Agent configuration after defaults are resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentConfig {
    /// Configuration format; must be 1.
    pub format: u32,
    /// Base URL of the Otti server.
    pub server_url: Url,
    /// Name of the self subject node.
    pub name: String,
    /// Kind of the self subject node.
    pub kind: AgentKind,
    /// Directory holding the collect token and persisted weak identity.
    pub state_dir: PathBuf,
    /// Single-use join token exchanged on first start, if configured.
    pub join_token: Option<String>,
    /// `io.otti.*` labels of the self subject node.
    pub labels: BTreeMap<String, String>,
    /// Native services observed on the host.
    pub native_services: Vec<NativeServiceConfig>,
    /// Interval between heartbeats, in seconds.
    pub heartbeat_interval_seconds: u32,
    /// Interval between full snapshots, in seconds.
    pub snapshot_interval_seconds: u32,
}

/// Errors loading or parsing the agent configuration.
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
    /// The YAML text did not match the agent config schema.
    #[error("invalid agent config: {0}")]
    Parse(#[from] otti_api::YamlError),
    /// The config file declared a format this binary does not support.
    #[error("unsupported agent config format {got} (expected {expected})")]
    UnsupportedFormat {
        /// The `format` value found in the file.
        got: u32,
        /// The only config format this binary accepts.
        expected: u32,
    },
    /// The server URL could not be parsed.
    #[error("invalid server_url {value}: {source}")]
    InvalidServerUrl {
        /// The configured server URL text.
        value: String,
        /// The underlying URL parse error.
        #[source]
        source: url::ParseError,
    },
    /// A configured interval is not positive.
    #[error("invalid agent config: {field} must be at least 1")]
    InvalidInterval {
        /// Name of the interval field that is not positive.
        field: &'static str,
    },
    /// The operating system failed to report a home directory.
    #[error("cannot locate the state directory: {0}")]
    StateDirectory(#[from] etcetera::HomeDirError),
    /// The operating system provides no state directory.
    #[error("the operating system provides no state directory")]
    NoStateDirectory,
    /// The system host name could not be read as UTF-8.
    #[error("cannot determine the system host name")]
    Hostname,
}

/// Returns the system host name used as the default agent name.
pub fn get_default_agent_name() -> Result<String, ConfigError> {
    let _ = gethostname::gethostname();
    todo!()
}

/// Parses the agent configuration from `yaml`, resolving absent fields from
/// the defaults.
pub fn parse_agent_config(yaml: &str) -> Result<AgentConfig, ConfigError> {
    let _ = yaml;
    todo!()
}

/// Loads the agent configuration from `path`.
pub fn load_agent_config(path: &Path) -> Result<AgentConfig, ConfigError> {
    let _ = path;
    todo!()
}

/// Builds the JSON Schema of the agent YAML configuration file.
pub fn build_agent_config_schema() -> schemars::Schema {
    todo!()
}

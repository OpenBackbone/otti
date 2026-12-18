//! Agent YAML configuration and its defaults.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use etcetera::{AppStrategy, AppStrategyArgs, choose_app_strategy};
use otti_api::constant::{LABEL_PREFIX, NODE_KIND_MACHINE, NODE_KIND_VM};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::constant::{
    AGENT_CONFIG_FORMAT, APP_AUTHOR, APP_NAME, APP_TOP_LEVEL_DOMAIN,
    DEFAULT_HEARTBEAT_INTERVAL_SECONDS, DEFAULT_SNAPSHOT_INTERVAL_SECONDS,
    HEARTBEAT_INTERVAL_FIELD_NAME, HTTP_SCHEME, HTTPS_SCHEME, SNAPSHOT_INTERVAL_FIELD_NAME,
};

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
        match self {
            AgentKind::Machine => NODE_KIND_MACHINE,
            AgentKind::Vm => NODE_KIND_VM,
        }
    }
}

/// One collector configured on the agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum CollectorConfig {
    /// Containers of the local Docker daemon, grouped into Compose services.
    Docker {
        /// Unix socket path of the Docker daemon; defaults to `/var/run/docker.sock`.
        socket: Option<PathBuf>,
    },
    /// VMware Fusion virtual machines observed through `vmrun`.
    #[serde(rename = "vmware_fusion")]
    Fusion {
        /// Path of the `vmrun` program; defaults to `vmrun` on `PATH`.
        #[serde(default)]
        vmrun_path: Option<PathBuf>,
    },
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
    /// Declared metadata key/value pairs of the service node.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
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
    /// Declared metadata key/value pairs of the self subject node.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
    /// Native services observed on the host.
    #[serde(default)]
    pub native_services: Vec<NativeServiceConfig>,
    /// Collectors observed on the host.
    #[serde(default)]
    pub collectors: Vec<CollectorConfig>,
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
    /// Declared metadata key/value pairs of the self subject node.
    pub metadata: BTreeMap<String, String>,
    /// Native services observed on the host.
    pub native_services: Vec<NativeServiceConfig>,
    /// Collectors observed on the host.
    pub collectors: Vec<CollectorConfig>,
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
    /// The server URL uses a scheme other than HTTP or HTTPS.
    #[error("server_url {value} must use http or https")]
    UnsupportedServerUrlScheme {
        /// The configured server URL text.
        value: String,
    },
    /// A configured interval is not positive.
    #[error("invalid agent config: {field} must be at least 1")]
    InvalidInterval {
        /// Name of the interval field that is not positive.
        field: &'static str,
    },
    /// The agent subject name is empty or whitespace-only.
    #[error("agent name must not be empty")]
    EmptyName,
    /// A native service name is empty or whitespace-only.
    #[error("native service name must not be empty")]
    EmptyNativeServiceName,
    /// Two native services have the same name.
    #[error("duplicate native service name {name:?}")]
    DuplicateNativeServiceName {
        /// The repeated native service name.
        name: String,
    },
    /// More than one VMware Fusion collector is configured.
    #[error("only one vmware_fusion collector may be configured")]
    DuplicateFusionCollector,
    /// A label key does not start with the Otti label prefix.
    #[error("label key {key:?} must start with {prefix:?}")]
    InvalidLabelKey {
        /// The invalid label key.
        key: String,
        /// The required label prefix.
        prefix: &'static str,
    },
    /// A metadata key is empty or whitespace-only.
    #[error("metadata key {key:?} must not be empty")]
    InvalidMetadataKey {
        /// The invalid metadata key.
        key: String,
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
    gethostname::gethostname()
        .into_string()
        .map_err(|_| ConfigError::Hostname)
}

/// Parses the agent configuration from `yaml`, resolving absent fields from
/// the defaults.
pub fn parse_agent_config(yaml: &str) -> Result<AgentConfig, ConfigError> {
    let file: AgentConfigFile = otti_api::parse_yaml(yaml)?;
    if file.format != AGENT_CONFIG_FORMAT {
        return Err(ConfigError::UnsupportedFormat {
            got: file.format,
            expected: AGENT_CONFIG_FORMAT,
        });
    }
    let AgentConfigFile {
        format,
        server_url,
        name,
        kind,
        state_dir,
        join_token,
        labels,
        metadata,
        native_services,
        collectors,
        heartbeat_interval_seconds,
        snapshot_interval_seconds,
    } = file;
    let server_url = parse_server_url(&server_url)?;
    let name = match name {
        Some(name) => name,
        None => get_default_agent_name()?,
    };
    if name.trim().is_empty() {
        return Err(ConfigError::EmptyName);
    }
    validate_label_keys(&labels)?;
    validate_metadata_keys(&metadata)?;
    validate_native_services(&native_services)?;
    validate_collectors(&collectors)?;
    let state_dir = match state_dir {
        Some(state_dir) => state_dir,
        None => get_default_state_directory()?,
    };
    let heartbeat_interval_seconds = resolve_interval(
        heartbeat_interval_seconds,
        DEFAULT_HEARTBEAT_INTERVAL_SECONDS,
        HEARTBEAT_INTERVAL_FIELD_NAME,
    )?;
    let snapshot_interval_seconds = resolve_interval(
        snapshot_interval_seconds,
        DEFAULT_SNAPSHOT_INTERVAL_SECONDS,
        SNAPSHOT_INTERVAL_FIELD_NAME,
    )?;
    Ok(AgentConfig {
        format,
        server_url,
        name,
        kind: kind.unwrap_or_default(),
        state_dir,
        join_token,
        labels,
        metadata,
        native_services,
        collectors,
        heartbeat_interval_seconds,
        snapshot_interval_seconds,
    })
}

/// Loads the agent configuration from `path`.
pub fn load_agent_config(path: &Path) -> Result<AgentConfig, ConfigError> {
    let yaml = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    parse_agent_config(&yaml)
}

/// Builds the JSON Schema of the agent YAML configuration file.
pub fn build_agent_config_schema() -> schemars::Schema {
    schemars::schema_for!(AgentConfigFile)
}

fn parse_server_url(value: &str) -> Result<Url, ConfigError> {
    let url = Url::parse(value).map_err(|source| ConfigError::InvalidServerUrl {
        value: value.to_owned(),
        source,
    })?;
    match url.scheme() {
        HTTP_SCHEME | HTTPS_SCHEME => Ok(url),
        _ => Err(ConfigError::UnsupportedServerUrlScheme {
            value: value.to_owned(),
        }),
    }
}

fn resolve_interval(
    configured: Option<u32>,
    default_value: u32,
    field: &'static str,
) -> Result<u32, ConfigError> {
    let value = configured.unwrap_or(default_value);
    if value == 0 {
        return Err(ConfigError::InvalidInterval { field });
    }
    Ok(value)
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

fn validate_label_keys(labels: &BTreeMap<String, String>) -> Result<(), ConfigError> {
    for key in labels.keys() {
        if !key.starts_with(LABEL_PREFIX) {
            return Err(ConfigError::InvalidLabelKey {
                key: key.clone(),
                prefix: LABEL_PREFIX,
            });
        }
    }
    Ok(())
}

fn validate_metadata_keys(metadata: &BTreeMap<String, String>) -> Result<(), ConfigError> {
    match otti_api::find_invalid_metadata_key(metadata.keys().map(String::as_str)) {
        Some(key) => Err(ConfigError::InvalidMetadataKey {
            key: key.to_owned(),
        }),
        None => Ok(()),
    }
}

fn validate_native_services(services: &[NativeServiceConfig]) -> Result<(), ConfigError> {
    let mut names = BTreeSet::new();
    for service in services {
        if service.name.trim().is_empty() {
            return Err(ConfigError::EmptyNativeServiceName);
        }
        if !names.insert(service.name.as_str()) {
            return Err(ConfigError::DuplicateNativeServiceName {
                name: service.name.clone(),
            });
        }
        validate_label_keys(&service.labels)?;
        validate_metadata_keys(&service.metadata)?;
    }
    Ok(())
}

fn validate_collectors(collectors: &[CollectorConfig]) -> Result<(), ConfigError> {
    let fusion_count = collectors
        .iter()
        .filter(|collector| matches!(collector, CollectorConfig::Fusion { .. }))
        .count();
    if fusion_count > 1 {
        return Err(ConfigError::DuplicateFusionCollector);
    }
    Ok(())
}

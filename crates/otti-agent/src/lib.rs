//! Otti agent: collects a host's nodes and reports them to an Otti server.
//!
//! The agent depends on `otti-api` only and never on `otti-core`.

pub mod agent;
pub mod api;
pub mod cli;
pub mod collectors;
pub mod config;
pub mod constant;
pub mod docker;
pub mod error;
pub mod identity;
pub mod native_service;
pub mod self_node;
pub mod snapshot;
pub mod state;

pub use api::{AgentApi, AgentApiClient, ApiError, classify_http_error};
pub use config::{
    AgentConfig, AgentConfigFile, AgentKind, CollectorConfig, ConfigError, NativeServiceConfig,
    build_agent_config_schema, get_default_agent_name, load_agent_config, parse_agent_config,
};
pub use docker::{
    DockerCollector, DockerContainer, DockerContainerSource, DockerEventWatcher, DockerServiceNode,
    aggregate_docker_containers, parse_compose_depends_on, should_rescan_for_docker_event,
};
pub use error::AgentError;
pub use identity::{
    AgentIdentity, IdentityError, build_identity_keys, load_or_create_weak_identity,
    parse_ifconfig_mac_addresses, parse_ioreg_platform_uuid, parse_linux_mac_addresses,
    parse_machine_id, parse_smbios_identity_key, resolve_agent_identity,
};
pub use native_service::{NativeServiceCollector, NativeServiceNode};
pub use self_node::SelfNode;
pub use snapshot::SnapshotBuilder;
pub use state::{AgentState, StateError, ensure_collect_token};

//! Agent configuration parsing, defaults and schema drift.

mod common;

use std::path::PathBuf;

use common::constant::*;
use otti_agent::config::{
    AgentKind, CollectorConfig, ConfigError, build_agent_config_schema, load_agent_config,
    parse_agent_config,
};
use otti_agent::constant::{
    AGENT_APP_NAME, AGENT_CONFIG_FORMAT, DEFAULT_HEARTBEAT_INTERVAL_SECONDS,
    DEFAULT_SNAPSHOT_INTERVAL_SECONDS,
};
use otti_api::{ServerUrlError, YamlConfigError};
use otti_test_support::constant::{SYNTHETIC_SERVER_URL, UNSUPPORTED_CONFIG_FORMAT};
use url::Url;

#[test]
fn minimal_config_uses_defaults() {
    let parsed = parse_agent_config(CONFIG_MINIMAL_YAML).expect("valid config");
    assert_eq!(parsed.format, AGENT_CONFIG_FORMAT);
    assert_eq!(
        parsed.server_url,
        Url::parse(SYNTHETIC_SERVER_URL).expect("server URL")
    );
    assert_eq!(parsed.kind, AgentKind::Machine);
    assert!(!parsed.name.is_empty());
    assert!(parsed.state_dir.ends_with(AGENT_APP_NAME));
    assert!(parsed.join_token.is_none());
    assert!(parsed.labels.is_empty());
    assert!(parsed.native_services.is_empty());
    assert!(parsed.collectors.is_empty());
    assert_eq!(
        parsed.heartbeat_interval_seconds,
        DEFAULT_HEARTBEAT_INTERVAL_SECONDS
    );
    assert_eq!(
        parsed.snapshot_interval_seconds,
        DEFAULT_SNAPSHOT_INTERVAL_SECONDS
    );
}

#[test]
fn valid_config_overrides_every_field() {
    let parsed = parse_agent_config(CONFIG_VALID_YAML).expect("valid config");
    assert_eq!(parsed.format, AGENT_CONFIG_FORMAT);
    assert_eq!(
        parsed.server_url,
        Url::parse(TEST_SERVER_URL).expect("server URL")
    );
    assert_eq!(parsed.name, TEST_AGENT_NAME);
    assert_eq!(parsed.kind, AgentKind::Vm);
    assert_eq!(parsed.state_dir, PathBuf::from(TEST_STATE_DIRECTORY));
    assert_eq!(parsed.join_token.as_deref(), Some(TEST_JOIN_TOKEN));
    assert_eq!(
        parsed.labels.get(TEST_LABEL_KEY).map(String::as_str),
        Some(TEST_LABEL_VALUE)
    );
    assert_eq!(
        parsed.labels.get(TEST_ROUTE_VIA_KEY).map(String::as_str),
        Some(TEST_ROUTE_VIA_VALUE)
    );
    let service_names: Vec<&str> = parsed
        .native_services
        .iter()
        .map(|service| service.name.as_str())
        .collect();
    assert_eq!(service_names, TEST_NATIVE_SERVICE_NAMES);
    assert_eq!(
        parsed.native_services[0]
            .labels
            .get(TEST_NATIVE_SERVICE_LABEL_KEY)
            .map(String::as_str),
        Some(TEST_NATIVE_SERVICE_LABEL_VALUE)
    );
    assert_eq!(
        parsed.collectors,
        vec![
            CollectorConfig::Docker {
                socket: Some(PathBuf::from(TEST_DOCKER_SOCKET_PATH)),
            },
            CollectorConfig::Fusion {
                vmrun_path: Some(PathBuf::from(TEST_VMRUN_PATH)),
            },
        ]
    );
    assert_eq!(
        parsed.heartbeat_interval_seconds,
        TEST_HEARTBEAT_INTERVAL_SECONDS
    );
    assert_eq!(
        parsed.snapshot_interval_seconds,
        TEST_SNAPSHOT_INTERVAL_SECONDS
    );
}

#[test]
fn metadata_is_parsed_on_subject_and_native_services() {
    let parsed = parse_agent_config(CONFIG_METADATA_YAML).expect("valid metadata config");
    assert_eq!(
        parsed
            .metadata
            .get(TEST_SUBJECT_METADATA_KEY)
            .map(String::as_str),
        Some(TEST_SUBJECT_METADATA_VALUE)
    );
    assert_eq!(
        parsed
            .metadata
            .get(TEST_SUBJECT_METADATA_ENVIRONMENT_KEY)
            .map(String::as_str),
        Some(TEST_SUBJECT_METADATA_ENVIRONMENT_VALUE)
    );
    assert_eq!(
        parsed.native_services[0]
            .metadata
            .get(TEST_NATIVE_SERVICE_METADATA_KEY)
            .map(String::as_str),
        Some(TEST_NATIVE_SERVICE_METADATA_VALUE)
    );
}

#[test]
fn native_service_metadata_is_parsed() {
    let parsed =
        parse_agent_config(CONFIG_NATIVE_SERVICE_METADATA_YAML).expect("native service metadata");
    assert!(parsed.metadata.is_empty());
    assert_eq!(
        parsed.native_services[0]
            .metadata
            .get(TEST_NATIVE_SERVICE_METADATA_KEY)
            .map(String::as_str),
        Some(TEST_NATIVE_SERVICE_METADATA_VALUE)
    );
}

#[test]
fn empty_subject_metadata_key_is_rejected() {
    let error = parse_agent_config(CONFIG_METADATA_EMPTY_KEY_YAML).expect_err("empty metadata key");
    assert!(matches!(
        error,
        ConfigError::InvalidMetadataKey { key } if key == TEST_EMPTY_METADATA_KEY
    ));
}

#[test]
fn whitespace_native_service_metadata_key_is_rejected() {
    let error = parse_agent_config(CONFIG_NATIVE_SERVICE_METADATA_EMPTY_KEY_YAML)
        .expect_err("whitespace metadata key");
    assert!(matches!(
        error,
        ConfigError::InvalidMetadataKey { key } if key == TEST_WHITESPACE_METADATA_KEY
    ));
}

#[test]
fn docker_collector_entry_parses_configured_socket() {
    let parsed = parse_agent_config(CONFIG_COLLECTORS_DOCKER_YAML).expect("valid config");
    assert_eq!(
        parsed.collectors,
        vec![CollectorConfig::Docker {
            socket: Some(PathBuf::from(TEST_DOCKER_SOCKET_PATH)),
        }]
    );
}

#[test]
fn docker_collector_entry_defaults_socket_when_omitted() {
    let parsed =
        parse_agent_config(CONFIG_COLLECTORS_DOCKER_DEFAULT_SOCKET_YAML).expect("valid config");
    assert_eq!(
        parsed.collectors,
        vec![CollectorConfig::Docker { socket: None }]
    );
}

#[test]
fn fusion_collector_parses_and_defaults_vmrun_path() {
    let valid = parse_agent_config(CONFIG_VALID_YAML).expect("valid config");
    assert_eq!(
        valid.collectors[1],
        CollectorConfig::Fusion {
            vmrun_path: Some(PathBuf::from(TEST_VMRUN_PATH)),
        }
    );
    let example = parse_agent_config(EXAMPLE_CONFIG_YAML).expect("example config");
    assert_eq!(
        example.collectors[1],
        CollectorConfig::Fusion { vmrun_path: None }
    );
}

#[test]
fn duplicate_fusion_collector_entries_are_rejected() {
    let error = parse_agent_config(CONFIG_DUPLICATE_FUSION_COLLECTORS_YAML)
        .expect_err("duplicate fusion collectors");
    assert!(matches!(error, ConfigError::DuplicateFusionCollector));
}

#[test]
fn unknown_collector_field_is_rejected() {
    assert!(parse_agent_config(CONFIG_COLLECTOR_UNKNOWN_FIELD_YAML).is_err());
    assert!(parse_agent_config(CONFIG_COLLECTOR_FUSION_UNKNOWN_FIELD_YAML).is_err());
}

#[test]
fn unknown_field_is_rejected() {
    assert!(parse_agent_config(CONFIG_UNKNOWN_FIELD_YAML).is_err());
}

#[test]
fn empty_name_is_rejected() {
    let error = parse_agent_config(CONFIG_EMPTY_NAME_YAML).expect_err("empty name");
    assert!(matches!(error, ConfigError::EmptyName));
}

#[test]
fn empty_native_service_name_is_rejected() {
    let error = parse_agent_config(CONFIG_EMPTY_NATIVE_SERVICE_NAME_YAML)
        .expect_err("empty native service name");
    assert!(matches!(error, ConfigError::EmptyNativeServiceName));
}

#[test]
fn duplicate_native_service_names_are_rejected() {
    let error = parse_agent_config(CONFIG_DUPLICATE_NATIVE_SERVICE_NAMES_YAML)
        .expect_err("duplicate native service names");
    assert!(matches!(
        error,
        ConfigError::DuplicateNativeServiceName { name } if name == TEST_NATIVE_SERVICE_NAME
    ));
}

#[test]
fn invalid_subject_label_key_is_rejected() {
    let error = parse_agent_config(CONFIG_BAD_SUBJECT_LABEL_KEY_YAML)
        .expect_err("invalid subject label key");
    assert!(matches!(error, ConfigError::InvalidLabelKey { .. }));
}

#[test]
fn invalid_native_service_label_key_is_rejected() {
    let error = parse_agent_config(CONFIG_BAD_NATIVE_SERVICE_LABEL_KEY_YAML)
        .expect_err("invalid native service label key");
    assert!(matches!(error, ConfigError::InvalidLabelKey { .. }));
}

#[test]
fn mismatched_format_is_rejected() {
    let error = parse_agent_config(CONFIG_FORMAT_MISMATCH_YAML).expect_err("format mismatch");
    assert!(matches!(
        error,
        ConfigError::Parse(YamlConfigError::UnsupportedFormat { got, expected })
            if got == UNSUPPORTED_CONFIG_FORMAT && expected == AGENT_CONFIG_FORMAT
    ));
}

#[test]
fn zero_heartbeat_interval_is_rejected() {
    let error = parse_agent_config(CONFIG_ZERO_HEARTBEAT_YAML).expect_err("zero heartbeat");
    assert!(matches!(error, ConfigError::InvalidInterval { .. }));
}

#[test]
fn zero_snapshot_interval_is_rejected() {
    let error = parse_agent_config(CONFIG_ZERO_SNAPSHOT_YAML).expect_err("zero snapshot");
    assert!(matches!(error, ConfigError::InvalidInterval { .. }));
}

#[test]
fn missing_format_is_rejected() {
    assert!(parse_agent_config(CONFIG_MISSING_FORMAT_YAML).is_err());
}

#[test]
fn missing_server_url_is_rejected() {
    assert!(parse_agent_config(CONFIG_MISSING_SERVER_URL_YAML).is_err());
}

#[test]
fn bad_server_url_is_rejected() {
    let error = parse_agent_config(CONFIG_BAD_SERVER_URL_YAML).expect_err("bad server URL");
    assert!(matches!(
        error,
        ConfigError::ServerUrl(ServerUrlError::Invalid { .. })
    ));
}

#[test]
fn malformed_yaml_is_reported() {
    let error = parse_agent_config(CONFIG_PARSE_ERROR_YAML).expect_err("wrong field type");
    assert!(matches!(error, ConfigError::Parse(_)));
}

#[test]
fn missing_file_is_reported() {
    let directory = tempfile::tempdir().expect("temp dir");
    let missing = directory.path().join(MISSING_CONFIG_FILE_NAME);
    let error = load_agent_config(&missing).expect_err("missing config file");
    assert!(matches!(
        error,
        ConfigError::Read { path, source }
            if path == missing && source.kind() == std::io::ErrorKind::NotFound
    ));
}

#[test]
fn valid_config_file_loads_from_disk() {
    let directory = tempfile::tempdir().expect("temp dir");
    let config_path = directory.path().join(CLI_CONFIG_FILE_NAME);
    std::fs::write(&config_path, CONFIG_VALID_YAML).expect("write config file");
    let loaded = load_agent_config(&config_path).expect("valid config file");
    let parsed = parse_agent_config(CONFIG_VALID_YAML).expect("valid config text");
    assert_eq!(loaded, parsed);
}

#[test]
fn example_config_parses() {
    let parsed = parse_agent_config(EXAMPLE_CONFIG_YAML).expect("example config");
    assert_eq!(parsed.format, AGENT_CONFIG_FORMAT);
    assert_eq!(
        parsed.server_url,
        Url::parse(SYNTHETIC_SERVER_URL).expect("server URL")
    );
    assert_eq!(parsed.name, TEST_AGENT_NAME);
    assert_eq!(parsed.state_dir, PathBuf::from(EXAMPLE_STATE_DIRECTORY));
    assert_eq!(parsed.native_services.len(), 1);
    assert_eq!(parsed.native_services[0].name, TEST_NATIVE_SERVICE_NAME);
    assert_eq!(
        parsed.labels.get(TEST_LABEL_KEY).map(String::as_str),
        Some(TEST_LABEL_VALUE)
    );
    assert_eq!(
        parsed.labels.get(TEST_ROUTE_VIA_KEY).map(String::as_str),
        Some(TEST_ROUTE_VIA_VALUE)
    );
    assert_eq!(
        parsed.native_services[0]
            .labels
            .get(TEST_NATIVE_SERVICE_LABEL_KEY)
            .map(String::as_str),
        Some(TEST_NATIVE_SERVICE_LABEL_VALUE)
    );
    assert_eq!(
        parsed.collectors,
        vec![
            CollectorConfig::Docker { socket: None },
            CollectorConfig::Fusion { vmrun_path: None },
        ]
    );
}

#[test]
fn generated_schema_matches_committed_file() {
    let generated = serde_json::to_string_pretty(&build_agent_config_schema())
        .expect("serialize agent config schema");
    let content = format!("{generated}\n");
    if std::env::var_os(AGENT_SCHEMA_UPDATE_ENVIRONMENT_VARIABLE).is_some() {
        std::fs::write(AGENT_SCHEMA_FILE_PATH, content).expect("write config.schema.json");
        return;
    }
    let committed =
        std::fs::read_to_string(AGENT_SCHEMA_FILE_PATH).expect("read config.schema.json");
    assert_eq!(
        committed, content,
        "config.schema.json is out of date; regenerate it with {AGENT_SCHEMA_UPDATE_ENVIRONMENT_VARIABLE}=1 cargo test -p otti-agent generated_schema_matches_committed_file"
    );
}

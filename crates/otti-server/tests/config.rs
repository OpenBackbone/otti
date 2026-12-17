//! Server configuration defaults and YAML parsing.

mod common;

use std::path::PathBuf;

use common::constant::*;
use otti_core::config::{Config, Level};
use otti_core::rules::RuleId;
use otti_server::config::{
    ConfigError, build_default_server_config, load_server_config, parse_server_config,
};
use otti_server::constant::{
    APP_NAME, DEFAULT_BIND_ADDRESS, DEFAULT_MAX_REQUEST_BODY_BYTES, SERVER_CONFIG_FORMAT,
};

#[test]
fn defaults_use_loopback_and_core_defaults() {
    let config = build_default_server_config().expect("default config");
    assert_eq!(config.format, SERVER_CONFIG_FORMAT);
    assert_eq!(config.bind_address, DEFAULT_BIND_ADDRESS);
    assert_eq!(config.core, Config::default());
    assert_eq!(
        config.max_request_body_bytes,
        DEFAULT_MAX_REQUEST_BODY_BYTES
    );
    assert!(config.state_dir.ends_with(APP_NAME));
}

#[test]
fn minimal_yaml_uses_defaults() {
    let parsed = parse_server_config(CONFIG_MINIMAL_YAML).expect("valid config");
    let defaults = build_default_server_config().expect("default config");
    assert_eq!(parsed, defaults);
}

#[test]
fn valid_yaml_overrides_every_field() {
    let parsed = parse_server_config(CONFIG_VALID_YAML).expect("valid config");
    assert_eq!(parsed.format, SERVER_CONFIG_FORMAT);
    assert_eq!(
        parsed.bind_address,
        TEST_BIND_ADDRESS.parse().expect("bind address")
    );
    assert_eq!(parsed.state_dir, PathBuf::from(TEST_STATE_DIRECTORY));
    assert_eq!(
        parsed.core.heartbeat_ttl_seconds,
        TEST_HEARTBEAT_TTL_SECONDS
    );
    assert_eq!(parsed.core.boot_grace_seconds, TEST_BOOT_GRACE_SECONDS);
    assert_eq!(parsed.core.clock_skew_seconds, TEST_CLOCK_SKEW_SECONDS);
    assert_eq!(parsed.core.max_metadata_bytes, TEST_MAX_METADATA_BYTES);
    assert_eq!(parsed.core.get_level(RuleId::ClockSkew), Level::Warning);
    assert_eq!(parsed.max_request_body_bytes, TEST_MAX_REQUEST_BODY_BYTES);
}

#[test]
fn mismatched_format_is_rejected() {
    let error = parse_server_config(CONFIG_FORMAT_MISMATCH_YAML).expect_err("format mismatch");
    assert!(matches!(
        error,
        ConfigError::UnsupportedFormat { got, expected }
            if got == UNSUPPORTED_CONFIG_FORMAT && expected == SERVER_CONFIG_FORMAT
    ));
}

#[test]
fn unknown_field_is_rejected() {
    assert!(parse_server_config(CONFIG_UNKNOWN_FIELD_YAML).is_err());
}

#[test]
fn missing_file_is_reported() {
    let directory = tempfile::tempdir().expect("temp dir");
    let missing = directory.path().join(MISSING_CONFIG_FILE_NAME);
    let error = load_server_config(Some(&missing)).expect_err("missing config file");
    assert!(matches!(
        error,
        ConfigError::Read { path, source }
            if path == missing && source.kind() == std::io::ErrorKind::NotFound
    ));
}

#[test]
fn malformed_yaml_is_reported() {
    let error = parse_server_config(CONFIG_PARSE_ERROR_YAML).expect_err("wrong field type");
    assert!(matches!(error, ConfigError::Parse(_)));
}

#[test]
fn missing_format_is_rejected() {
    assert!(parse_server_config(CONFIG_MISSING_FORMAT_YAML).is_err());
}

#[test]
fn unreadable_config_path_is_reported() {
    let directory = tempfile::tempdir().expect("temp dir");
    let error = load_server_config(Some(directory.path())).expect_err("directory is not a file");
    assert!(matches!(error, ConfigError::Read { .. }));
}

#[test]
fn valid_config_file_loads_from_disk() {
    let directory = tempfile::tempdir().expect("temp dir");
    let config_path = directory.path().join(CLI_CONFIG_FILE_NAME);
    std::fs::write(&config_path, CONFIG_VALID_YAML).expect("write config file");
    let loaded = load_server_config(Some(&config_path)).expect("valid config file");
    let parsed = parse_server_config(CONFIG_VALID_YAML).expect("valid config text");
    assert_eq!(loaded, parsed);
}

#[test]
fn omitted_config_path_yields_defaults() {
    let loaded = load_server_config(None).expect("default config");
    let defaults = build_default_server_config().expect("default config");
    assert_eq!(loaded, defaults);
}

#[test]
fn invalid_change_lease_configuration_is_rejected() {
    for yaml in [
        CONFIG_CHANGE_LEASE_ZERO_YAML,
        CONFIG_CHANGE_LEASE_ABOVE_MAXIMUM_YAML,
    ] {
        let parsed = parse_server_config(yaml);
        if let Ok(config) = &parsed {
            let _ = config
                .core
                .validate()
                .expect_err("invalid change lease configuration accepted");
        }
        assert!(
            parsed.is_err(),
            "invalid change lease configuration accepted"
        );
    }
}

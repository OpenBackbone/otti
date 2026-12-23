//! Configuration and token file resolution.

mod common;

use std::ffi::OsStr;

use clap::Parser;
use common::constant::*;
use common::{parse_test_command_line, write_test_token_file};
use otti_api::constant::ADMIN_TOKEN_FILE_NAME;
use otti_cli::cli::CommandLine;
use otti_cli::config::{
    ConfigError, TokenError, load_token, resolve_config, resolve_config_with_environment,
};
use otti_cli::constant::{
    CLI_PROGRAM_NAME, CONFIG_FILE_NAME, DEFAULT_SERVER_URL, ENV_CONFIG_FILE, ENV_SERVER_URL,
    ENV_TOKEN_FILE,
};
use url::Url;

fn lookup_test_environment(
    name: &str,
    server_url: Option<&str>,
    token_file: Option<&str>,
    config_file: Option<&str>,
) -> Option<String> {
    match name {
        ENV_SERVER_URL => server_url.map(str::to_owned),
        ENV_TOKEN_FILE => token_file.map(str::to_owned),
        ENV_CONFIG_FILE => config_file.map(str::to_owned),
        _ => None,
    }
}

#[test]
fn flags_override_server_and_token_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = temp_dir.path().join(ALTERNATE_TOKEN_FILE_NAME);
    let command_line = parse_test_command_line(TEST_SERVER_URL, &token_path, &[CLI_GRAPH_COMMAND]);
    let config = resolve_config(&command_line).expect("resolve config");
    assert_eq!(
        config.server_url,
        Url::parse(TEST_SERVER_URL).expect("server URL")
    );
    assert_eq!(config.token_file, token_path);
}

#[test]
fn flags_override_environment_values() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let flag_token_path = temp_dir.path().join(ALTERNATE_TOKEN_FILE_NAME);
    let environment_token_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    let environment_token_text = environment_token_path.to_string_lossy().into_owned();
    let missing_config_path = temp_dir.path().join(CONFIG_FILE_NAME);
    let missing_config_text = missing_config_path.to_string_lossy().into_owned();
    let command_line =
        parse_test_command_line(TEST_SERVER_URL, &flag_token_path, &[CLI_GRAPH_COMMAND]);
    let config = resolve_config_with_environment(&command_line, &|name| {
        lookup_test_environment(
            name,
            Some(ENVIRONMENT_SERVER_URL),
            Some(environment_token_text.as_str()),
            Some(missing_config_text.as_str()),
        )
    })
    .expect("resolve config with environment");
    assert_eq!(
        config.server_url,
        Url::parse(TEST_SERVER_URL).expect("server URL")
    );
    assert_eq!(config.token_file, flag_token_path);
}

#[test]
fn environment_values_apply_without_flags() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let environment_token_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    let environment_token_text = environment_token_path.to_string_lossy().into_owned();
    let missing_config_path = temp_dir.path().join(CONFIG_FILE_NAME);
    let missing_config_text = missing_config_path.to_string_lossy().into_owned();
    let command_line = CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_GRAPH_COMMAND])
        .expect("parse graph command");
    let config = resolve_config_with_environment(&command_line, &|name| {
        lookup_test_environment(
            name,
            Some(ENVIRONMENT_SERVER_URL),
            Some(environment_token_text.as_str()),
            Some(missing_config_text.as_str()),
        )
    })
    .expect("resolve config from environment");
    assert_eq!(
        config.server_url,
        Url::parse(ENVIRONMENT_SERVER_URL).expect("environment server URL")
    );
    assert_eq!(config.token_file, environment_token_path);
}

#[test]
fn default_server_url_applies_without_flag_or_environment() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let environment_token_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    let environment_token_text = environment_token_path.to_string_lossy().into_owned();
    let missing_config_path = temp_dir.path().join(CONFIG_FILE_NAME);
    let missing_config_text = missing_config_path.to_string_lossy().into_owned();
    let command_line = CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_GRAPH_COMMAND])
        .expect("parse graph command");
    let config = resolve_config_with_environment(&command_line, &|name| {
        lookup_test_environment(
            name,
            None,
            Some(environment_token_text.as_str()),
            Some(missing_config_text.as_str()),
        )
    })
    .expect("resolve config with default server");
    assert_eq!(
        config.server_url,
        Url::parse(DEFAULT_SERVER_URL).expect("default server URL")
    );
    assert_eq!(config.token_file, environment_token_path);
}

#[test]
fn default_token_file_uses_otti_state_directory() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let missing_config_path = temp_dir.path().join(CONFIG_FILE_NAME);
    let missing_config_text = missing_config_path.to_string_lossy().into_owned();
    let command_line = CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_GRAPH_COMMAND])
        .expect("parse graph command");
    let config = resolve_config_with_environment(&command_line, &|name| {
        lookup_test_environment(
            name,
            Some(DEFAULT_SERVER_URL),
            None,
            Some(missing_config_text.as_str()),
        )
    })
    .expect("resolve default token file");
    assert_eq!(
        config.token_file.file_name(),
        Some(OsStr::new(ADMIN_TOKEN_FILE_NAME))
    );
}

#[test]
fn unsupported_server_url_scheme_is_rejected() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let missing_config_path = temp_dir.path().join(CONFIG_FILE_NAME);
    let missing_config_text = missing_config_path.to_string_lossy().into_owned();
    let command_line = CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_GRAPH_COMMAND])
        .expect("parse graph command");
    let error = resolve_config_with_environment(&command_line, &|name| {
        lookup_test_environment(
            name,
            Some(UNSUPPORTED_SCHEME_SERVER_URL),
            None,
            Some(missing_config_text.as_str()),
        )
    })
    .expect_err("unsupported server scheme");
    assert!(matches!(
        error,
        ConfigError::UnsupportedServerUrlScheme { value }
            if value == UNSUPPORTED_SCHEME_SERVER_URL
    ));
}

#[test]
fn resolve_config_does_not_read_token_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let missing_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    let command_line =
        parse_test_command_line(DEFAULT_SERVER_URL, &missing_path, &[CLI_GRAPH_COMMAND]);
    let config = resolve_config(&command_line).expect("resolve config without reading token");
    assert_eq!(config.token_file, missing_path);
}

#[test]
fn load_token_reads_and_trims_token_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = write_test_token_file(temp_dir.path());
    let token = load_token(&token_path).expect("load token");
    assert_eq!(token, TEST_ADMIN_TOKEN);
}

#[test]
fn missing_token_file_is_missing_error() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let missing_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    let error = load_token(&missing_path).expect_err("missing token file");
    assert!(matches!(error, TokenError::Missing { path } if path == missing_path));
}

#[test]
fn empty_token_file_is_empty_error() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    std::fs::write(&token_path, EMPTY_TOKEN_FILE_CONTENT).expect("write empty token file");
    let error = load_token(&token_path).expect_err("empty token file");
    assert!(matches!(error, TokenError::Empty { path } if path == token_path));
}

#[test]
fn token_file_with_internal_whitespace_is_rejected() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    std::fs::write(&token_path, MULTILINE_TOKEN_FILE_CONTENT).expect("write multiline token file");
    let error = load_token(&token_path).expect_err("multiline token file");
    assert!(matches!(
        error,
        TokenError::ContainsWhitespace { path } if path == token_path
    ));
}

#[test]
fn directory_token_path_is_read_error() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = temp_dir.path().to_path_buf();
    let error = load_token(&token_path).expect_err("directory token path");
    assert!(matches!(error, TokenError::Read { path, .. } if path == token_path));
}

//! Configuration and token file resolution.

mod common;

use std::path::{Path, PathBuf};

use clap::Parser;
use common::constant::*;
use common::{parse_test_command_line, write_test_token_file};
use otti_api::{ServerUrlError, YamlConfigError};
use otti_cli::cli::CommandLine;
use otti_cli::config::{
    CliConfig, ConfigError, TokenError, load_token, resolve_config, resolve_config_with_environment,
};
use otti_cli::constant::{
    CLI_CONFIG_FORMAT, CLI_PROGRAM_NAME, CONFIG_FILE_NAME, ENV_CONFIG_FILE, ENV_SERVER_URL,
    ENV_STATE_DIR, ENV_TOKEN_FILE,
};
use otti_test_support::constant::{SYNTHETIC_SERVER_URL, UNSUPPORTED_SERVER_URL};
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

fn write_test_config_file(directory: &Path, contents: &str) -> PathBuf {
    let path = directory.join(CONFIG_FILE_NAME);
    std::fs::write(&path, contents).expect("write config file");
    path
}

fn resolve_with_test_environment(
    command_line: &CommandLine,
    server_url: Option<&str>,
    token_file: Option<&str>,
    config_file: Option<&str>,
) -> Result<CliConfig, ConfigError> {
    resolve_config_with_environment(command_line, &|name| {
        lookup_test_environment(name, server_url, token_file, config_file)
    })
}

fn parse_test_graph_command() -> CommandLine {
    CommandLine::try_parse_from([CLI_PROGRAM_NAME, CLI_GRAPH_COMMAND]).expect("parse graph command")
}

#[test]
fn flags_override_server_and_token_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = temp_dir.path().join(ALTERNATE_TOKEN_FILE_NAME);
    let command_line =
        parse_test_command_line(SYNTHETIC_SERVER_URL, &token_path, &[CLI_GRAPH_COMMAND]);
    let config = resolve_config(&command_line).expect("resolve config");
    assert_eq!(
        config.server_url,
        Url::parse(SYNTHETIC_SERVER_URL).expect("server URL")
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
        parse_test_command_line(SYNTHETIC_SERVER_URL, &flag_token_path, &[CLI_GRAPH_COMMAND]);
    let config = resolve_with_test_environment(
        &command_line,
        Some(ENVIRONMENT_SERVER_URL),
        Some(environment_token_text.as_str()),
        Some(missing_config_text.as_str()),
    )
    .expect("resolve config with environment");
    assert_eq!(
        config.server_url,
        Url::parse(SYNTHETIC_SERVER_URL).expect("server URL")
    );
    assert_eq!(config.token_file, flag_token_path);
}

#[test]
fn config_file_is_not_read_when_flags_set_both_fields() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let flag_token_path = temp_dir.path().join(ALTERNATE_TOKEN_FILE_NAME);
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_UNKNOWN_FIELD_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let command_line =
        parse_test_command_line(SYNTHETIC_SERVER_URL, &flag_token_path, &[CLI_GRAPH_COMMAND]);
    let config =
        resolve_with_test_environment(&command_line, None, None, Some(config_text.as_str()))
            .expect("resolve config without reading config file");
    assert_eq!(
        config.server_url,
        Url::parse(SYNTHETIC_SERVER_URL).expect("server URL")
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
    let command_line = parse_test_graph_command();
    let config = resolve_with_test_environment(
        &command_line,
        Some(ENVIRONMENT_SERVER_URL),
        Some(environment_token_text.as_str()),
        Some(missing_config_text.as_str()),
    )
    .expect("resolve config from environment");
    assert_eq!(
        config.server_url,
        Url::parse(ENVIRONMENT_SERVER_URL).expect("environment server URL")
    );
    assert_eq!(config.token_file, environment_token_path);
}

#[test]
fn environment_overrides_config_file_values() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_VALID_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let environment_token_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    let environment_token_text = environment_token_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let config = resolve_with_test_environment(
        &command_line,
        Some(ENVIRONMENT_SERVER_URL),
        Some(environment_token_text.as_str()),
        Some(config_text.as_str()),
    )
    .expect("resolve config from environment");
    assert_eq!(
        config.server_url,
        Url::parse(ENVIRONMENT_SERVER_URL).expect("environment server URL")
    );
    assert_eq!(config.token_file, environment_token_path);
}

#[test]
fn config_file_supplies_server_and_relative_token_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_VALID_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let config =
        resolve_with_test_environment(&command_line, None, None, Some(config_text.as_str()))
            .expect("resolve config from file");
    assert_eq!(
        config.server_url,
        Url::parse(CONFIG_SERVER_URL).expect("config server URL")
    );
    assert_eq!(
        config.token_file,
        temp_dir.path().join(CONFIG_RELATIVE_TOKEN_FILE_NAME)
    );
}

#[test]
fn config_file_is_not_read_when_environment_sets_both_fields() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_UNKNOWN_FIELD_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let environment_token_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    let environment_token_text = environment_token_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let config = resolve_with_test_environment(
        &command_line,
        Some(ENVIRONMENT_SERVER_URL),
        Some(environment_token_text.as_str()),
        Some(config_text.as_str()),
    )
    .expect("resolve config without reading invalid config file");
    assert_eq!(
        config.server_url,
        Url::parse(ENVIRONMENT_SERVER_URL).expect("environment server URL")
    );
    assert_eq!(config.token_file, environment_token_path);
}

#[test]
fn config_file_supplies_server_with_token_flag() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_VALID_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let flag_token_path = temp_dir.path().join(ALTERNATE_TOKEN_FILE_NAME);
    let flag_token_text = flag_token_path.to_string_lossy().into_owned();
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_TOKEN_FILE_FLAG,
        flag_token_text.as_str(),
        CLI_GRAPH_COMMAND,
    ])
    .expect("parse graph command with token flag");
    let config =
        resolve_with_test_environment(&command_line, None, None, Some(config_text.as_str()))
            .expect("resolve config from file and flag");
    assert_eq!(
        config.server_url,
        Url::parse(CONFIG_SERVER_URL).expect("config server URL")
    );
    assert_eq!(config.token_file, flag_token_path);
}

#[test]
fn config_file_supplies_token_file_with_server_environment() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_VALID_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let config = resolve_with_test_environment(
        &command_line,
        Some(ENVIRONMENT_SERVER_URL),
        None,
        Some(config_text.as_str()),
    )
    .expect("resolve config from file and environment");
    assert_eq!(
        config.server_url,
        Url::parse(ENVIRONMENT_SERVER_URL).expect("environment server URL")
    );
    assert_eq!(
        config.token_file,
        temp_dir.path().join(CONFIG_RELATIVE_TOKEN_FILE_NAME)
    );
}

#[test]
fn missing_explicit_config_file_is_read_error() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let missing_config_path = temp_dir.path().join(CONFIG_FILE_NAME);
    let missing_config_text = missing_config_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let error = resolve_with_test_environment(
        &command_line,
        None,
        None,
        Some(missing_config_text.as_str()),
    )
    .expect_err("missing config file");
    assert!(matches!(
        error,
        ConfigError::ConfigRead { path, source }
            if path == missing_config_path && source.kind() == std::io::ErrorKind::NotFound
    ));
}

#[test]
fn config_file_supplies_absolute_token_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_ABSOLUTE_TOKEN_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let config =
        resolve_with_test_environment(&command_line, None, None, Some(config_text.as_str()))
            .expect("resolve config from file");
    assert_eq!(
        config.server_url,
        Url::parse(CONFIG_SERVER_URL).expect("config server URL")
    );
    assert_eq!(config.token_file, PathBuf::from(CONFIG_ABSOLUTE_TOKEN_PATH));
}

#[test]
fn missing_connection_without_configured_server_or_token() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_NO_CONNECTION_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let error =
        resolve_with_test_environment(&command_line, None, None, Some(config_text.as_str()))
            .expect_err("missing connection");
    assert!(matches!(error, ConfigError::MissingConnection));
}

#[test]
fn config_file_without_token_file_is_missing_connection() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_SERVER_ONLY_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let error =
        resolve_with_test_environment(&command_line, None, None, Some(config_text.as_str()))
            .expect_err("missing token file");
    assert!(matches!(error, ConfigError::MissingConnection));
}

#[test]
fn flag_server_without_token_file_is_missing_connection() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_NO_CONNECTION_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_SERVER_FLAG,
        SYNTHETIC_SERVER_URL,
        CLI_GRAPH_COMMAND,
    ])
    .expect("parse graph command with server flag");
    let error =
        resolve_with_test_environment(&command_line, None, None, Some(config_text.as_str()))
            .expect_err("missing token file");
    assert!(matches!(error, ConfigError::MissingConnection));
}

#[test]
fn config_file_with_unsupported_format_is_rejected() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_FORMAT_MISMATCH_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let error =
        resolve_with_test_environment(&command_line, None, None, Some(config_text.as_str()))
            .expect_err("unsupported config format");
    assert!(matches!(
        error,
        ConfigError::ConfigParse { path, source }
            if path == config_path
                && matches!(
                    *source,
                    YamlConfigError::UnsupportedFormat { got, expected }
                        if got == UNSUPPORTED_CONFIG_FORMAT && expected == CLI_CONFIG_FORMAT
                )
    ));
}

#[test]
fn config_file_with_unknown_field_is_rejected() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_UNKNOWN_FIELD_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let error =
        resolve_with_test_environment(&command_line, None, None, Some(config_text.as_str()))
            .expect_err("unknown config field");
    assert!(matches!(
        error,
        ConfigError::ConfigParse { path, source }
            if path == config_path && matches!(*source, YamlConfigError::Parse(_))
    ));
}

#[test]
fn config_file_with_unsupported_server_url_scheme_is_rejected() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = write_test_config_file(temp_dir.path(), CONFIG_BAD_SERVER_URL_YAML);
    let config_text = config_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let error =
        resolve_with_test_environment(&command_line, None, None, Some(config_text.as_str()))
            .expect_err("unsupported config server URL scheme");
    assert!(matches!(
        error,
        ConfigError::ServerUrl(ServerUrlError::UnsupportedScheme { value })
            if value == UNSUPPORTED_SERVER_URL
    ));
}

#[test]
fn unsupported_server_url_scheme_is_rejected() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let missing_config_path = temp_dir.path().join(CONFIG_FILE_NAME);
    let missing_config_text = missing_config_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let error = resolve_with_test_environment(
        &command_line,
        Some(UNSUPPORTED_SERVER_URL),
        None,
        Some(missing_config_text.as_str()),
    )
    .expect_err("unsupported server scheme");
    assert!(matches!(
        error,
        ConfigError::ServerUrl(ServerUrlError::UnsupportedScheme { value })
            if value == UNSUPPORTED_SERVER_URL
    ));
}

#[test]
fn state_dir_flag_overrides_environment_and_default() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let flag_state_dir = temp_dir.path().join(TEST_EXISTING_STATE_DIRECTORY_NAME);
    let environment_state_dir = temp_dir.path().join(TEST_STATE_DIRECTORY_NAME);
    let environment_state_text = environment_state_dir.to_string_lossy().into_owned();
    let token_path = temp_dir.path().join(ALTERNATE_TOKEN_FILE_NAME);
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_GRAPH_COMMAND,
        CLI_STATE_DIR_FLAG,
        flag_state_dir.to_string_lossy().as_ref(),
    ])
    .expect("parse state-dir flag");
    let config = resolve_config_with_environment(&command_line, &|name| match name {
        ENV_STATE_DIR => Some(environment_state_text.clone()),
        _ => lookup_test_environment(
            name,
            Some(SYNTHETIC_SERVER_URL),
            Some(token_path.to_string_lossy().as_ref()),
            None,
        ),
    })
    .expect("resolve state directory");
    assert_eq!(config.state_dir, flag_state_dir);
}

#[test]
fn state_dir_environment_applies_without_flag() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let environment_state_dir = temp_dir.path().join(TEST_STATE_DIRECTORY_NAME);
    let environment_state_text = environment_state_dir.to_string_lossy().into_owned();
    let token_path = temp_dir.path().join(ALTERNATE_TOKEN_FILE_NAME);
    let token_text = token_path.to_string_lossy().into_owned();
    let command_line = parse_test_graph_command();
    let config = resolve_config_with_environment(&command_line, &|name| match name {
        ENV_STATE_DIR => Some(environment_state_text.clone()),
        _ => lookup_test_environment(
            name,
            Some(SYNTHETIC_SERVER_URL),
            Some(token_text.as_str()),
            None,
        ),
    })
    .expect("resolve state directory");
    assert_eq!(config.state_dir, environment_state_dir);
}

#[test]
fn resolve_config_does_not_read_token_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let missing_path = temp_dir.path().join(MISSING_TOKEN_FILE_NAME);
    let command_line =
        parse_test_command_line(SYNTHETIC_SERVER_URL, &missing_path, &[CLI_GRAPH_COMMAND]);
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

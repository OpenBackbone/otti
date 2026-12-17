//! Configuration and token file resolution.

mod common;

use common::constant::*;
use common::{parse_test_command_line, write_test_token_file};
use otti_cli::config::{TokenError, load_token, resolve_config};
use otti_cli::constant::DEFAULT_SERVER_URL;
use url::Url;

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
fn directory_token_path_is_read_error() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let token_path = temp_dir.path().to_path_buf();
    let error = load_token(&token_path).expect_err("directory token path");
    assert!(matches!(error, TokenError::Read { path, .. } if path == token_path));
}

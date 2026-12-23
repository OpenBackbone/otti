//! `otti connect` flow and configuration file writing.

mod common;

use std::path::{Path, PathBuf};

use clap::Parser;
use common::constant::*;
use common::{lookup_test_environment, write_test_token_file};
use otti_api::constant::{
    ADMIN_TOKEN_FILE_NAME, CHANGES_PATH, META_PATH, PRIVATE_DIRECTORY_MODE, PRIVATE_FILE_MODE,
};
use otti_api::parse_yaml;
use otti_cli::cli::{CommandLine, ConnectOptions};
use otti_cli::command::run_command_line;
use otti_cli::connect::run_connect;
use otti_cli::constant::{
    AUTHORIZATION_HEADER_NAME, CLI_CONFIG_FORMAT, CLI_PROGRAM_NAME, CONFIG_FILE_NAME,
    LINE_TERMINATOR, USAGE_CONNECT_REJECTS_SERVER_FLAG_MESSAGE,
    USAGE_CONNECT_REQUIRES_TOKEN_FILE_MESSAGE,
};
use otti_cli::error::CliError;
use otti_test_support::ScriptedHttpServer;
use otti_test_support::assert_bearer_authorization;
use otti_test_support::constant::SYNTHETIC_SERVER_URL;
use otti_test_support::get_mode;
use url::Url;

fn run_connect_with_environment(
    options: &ConnectOptions,
    token_file: Option<&Path>,
    config_file: Option<&str>,
    current_directory: &Path,
) -> (Result<(), CliError>, String) {
    let mut output = Vec::new();
    let result = run_connect(
        options,
        token_file,
        &|name| lookup_test_environment(name, None, None, config_file),
        current_directory,
        &mut output,
    );
    let text = String::from_utf8(output).expect("connect output is UTF-8");
    (result, text)
}

struct ConnectFixture {
    temp_dir: tempfile::TempDir,
    config_path: PathBuf,
}

impl ConnectFixture {
    fn new() -> Self {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let config_path = temp_dir.path().join(CONNECT_CONFIG_RELATIVE_PATH);
        Self {
            temp_dir,
            config_path,
        }
    }

    fn directory(&self) -> &Path {
        self.temp_dir.path()
    }

    fn config_path(&self) -> &Path {
        &self.config_path
    }

    fn run(
        &self,
        options: &ConnectOptions,
        token_file: Option<&Path>,
    ) -> (Result<(), CliError>, String) {
        let config_text = self.config_path.to_string_lossy().into_owned();
        run_connect_with_environment(
            options,
            token_file,
            Some(config_text.as_str()),
            self.directory(),
        )
    }
}

fn assert_connect_wrote_nothing(result: &Result<(), CliError>, output: &str, config_path: &Path) {
    assert!(result.is_err());
    assert!(output.is_empty());
    assert!(!config_path.exists());
}

fn assert_config_contents(config_path: &Path, server_url: &str, token_file: &Path) {
    let yaml = std::fs::read_to_string(config_path).expect("read config file");
    assert!(!yaml.contains(TEST_ADMIN_TOKEN));
    let config: serde_json::Value = parse_yaml(&yaml).expect("parse config YAML");
    assert_eq!(
        config[CONFIG_FORMAT_KEY].as_u64(),
        Some(u64::from(CLI_CONFIG_FORMAT))
    );
    assert_eq!(config[CONFIG_SERVER_KEY].as_str(), Some(server_url));
    assert_eq!(
        config[CONFIG_TOKEN_FILE_KEY].as_str(),
        Some(token_file.to_string_lossy().as_ref())
    );
    assert_eq!(get_mode(config_path), PRIVATE_FILE_MODE);
}

fn assert_connect_requests(requests: &[String]) {
    assert_eq!(requests.len(), 2);
    assert!(requests[0].starts_with(HTTP_GET_METHOD_PREFIX));
    assert!(requests[0].contains(META_PATH));
    assert!(!requests[0].contains(AUTHORIZATION_HEADER_NAME));
    assert!(requests[1].starts_with(HTTP_GET_METHOD_PREFIX));
    assert!(requests[1].contains(CHANGES_PATH));
    assert_bearer_authorization(&requests[1], TEST_ADMIN_TOKEN);
}

#[test]
fn connect_writes_config_and_prints_only_its_path() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let server = ScriptedHttpServer::start(vec![
        HTTP_META_OK_RESPONSE.to_vec(),
        HTTP_CHANGES_LIST_OK_RESPONSE.to_vec(),
    ]);
    write_test_token_file(temp_dir.path());
    let options = ConnectOptions {
        url: server.get_url(),
    };
    let config_path = temp_dir.path().join(CONNECT_CONFIG_RELATIVE_PATH);
    let (result, output) = run_connect_with_environment(
        &options,
        Some(Path::new(ADMIN_TOKEN_FILE_NAME)),
        Some(CONNECT_CONFIG_RELATIVE_PATH),
        temp_dir.path(),
    );
    result.expect("connect");
    let expected_output = [config_path.to_string_lossy().as_ref(), LINE_TERMINATOR].concat();
    assert_eq!(output, expected_output);
    assert!(!output.contains(TEST_ADMIN_TOKEN));
    assert_eq!(
        get_mode(&temp_dir.path().join(CONNECT_CONFIG_DIRECTORY_NAME)),
        PRIVATE_DIRECTORY_MODE
    );
    assert_config_contents(
        &config_path,
        options.url.as_ref(),
        &temp_dir.path().join(ADMIN_TOKEN_FILE_NAME),
    );
    assert_connect_requests(&server.get_requests());
}

#[test]
fn connect_writes_absolute_config_path() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let server = ScriptedHttpServer::start(vec![
        HTTP_META_OK_RESPONSE.to_vec(),
        HTTP_CHANGES_LIST_OK_RESPONSE.to_vec(),
    ]);
    let token_path = write_test_token_file(temp_dir.path());
    let options = ConnectOptions {
        url: server.get_url(),
    };
    let config_path = temp_dir.path().join(CONFIG_FILE_NAME);
    let config_text = config_path.to_string_lossy().into_owned();
    let (result, output) = run_connect_with_environment(
        &options,
        Some(&token_path),
        Some(config_text.as_str()),
        temp_dir.path(),
    );
    result.expect("connect");
    let expected_output = [config_path.to_string_lossy().as_ref(), LINE_TERMINATOR].concat();
    assert_eq!(output, expected_output);
    assert_config_contents(&config_path, options.url.as_ref(), &token_path);
}

#[test]
fn connect_writes_nothing_when_authenticated_check_fails() {
    let fixture = ConnectFixture::new();
    let server = ScriptedHttpServer::start(vec![
        HTTP_META_OK_RESPONSE.to_vec(),
        HTTP_UNAUTHORIZED_RESPONSE.to_vec(),
    ]);
    write_test_token_file(fixture.directory());
    let options = ConnectOptions {
        url: server.get_url(),
    };
    let (result, output) = fixture.run(&options, Some(Path::new(ADMIN_TOKEN_FILE_NAME)));
    let error = result.as_ref().expect_err("unauthorized token");
    assert!(matches!(error, CliError::Api(_)));
    assert_connect_wrote_nothing(&result, &output, fixture.config_path());
    assert_connect_requests(&server.get_requests());
}

#[test]
fn connect_writes_nothing_when_meta_check_fails() {
    let fixture = ConnectFixture::new();
    let server = ScriptedHttpServer::start(vec![HTTP_INTERNAL_ERROR_RESPONSE.to_vec()]);
    write_test_token_file(fixture.directory());
    let options = ConnectOptions {
        url: server.get_url(),
    };
    let (result, output) = fixture.run(&options, Some(Path::new(ADMIN_TOKEN_FILE_NAME)));
    let error = result.as_ref().expect_err("meta failure");
    assert!(matches!(error, CliError::Api(_)));
    assert_connect_wrote_nothing(&result, &output, fixture.config_path());
    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains(META_PATH));
    assert!(!requests[0].contains(AUTHORIZATION_HEADER_NAME));
}

#[test]
fn connect_requires_token_file_argument() {
    let fixture = ConnectFixture::new();
    let options = ConnectOptions {
        url: Url::parse(SYNTHETIC_SERVER_URL).expect("server URL"),
    };
    let (result, output) = fixture.run(&options, None);
    let error = result.expect_err("missing token file argument");
    assert!(matches!(
        &error,
        CliError::Usage(message) if message == USAGE_CONNECT_REQUIRES_TOKEN_FILE_MESSAGE
    ));
    assert!(output.is_empty());
}

#[test]
fn connect_writes_nothing_when_token_file_is_missing() {
    let fixture = ConnectFixture::new();
    let options = ConnectOptions {
        url: Url::parse(SYNTHETIC_SERVER_URL).expect("server URL"),
    };
    let (result, output) = fixture.run(&options, Some(Path::new(MISSING_TOKEN_FILE_NAME)));
    let error = result.as_ref().expect_err("missing token file");
    assert!(matches!(error, CliError::Token(_)));
    assert_connect_wrote_nothing(&result, &output, fixture.config_path());
}

#[test]
fn connect_rejects_global_server_flag_in_dispatch() {
    let command_line = CommandLine::try_parse_from([
        CLI_PROGRAM_NAME,
        CLI_SERVER_FLAG,
        SYNTHETIC_SERVER_URL,
        CLI_CONNECT_COMMAND,
        ENVIRONMENT_SERVER_URL,
        CLI_TOKEN_FILE_FLAG,
        ALTERNATE_TOKEN_FILE_NAME,
    ])
    .expect("parse connect with server flag");
    let mut output = Vec::new();
    let error = run_command_line(command_line, &mut output).expect_err("server flag rejected");
    assert!(matches!(
        &error,
        CliError::Usage(message) if message == USAGE_CONNECT_REJECTS_SERVER_FLAG_MESSAGE
    ));
    assert!(output.is_empty());
}

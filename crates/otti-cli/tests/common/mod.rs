#![allow(dead_code)]

//! Shared helpers for the integration tests.

pub mod constant;
pub mod fake_api;
pub mod fake_probe;

use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use clap::Parser;
use otti_api::constant::ADMIN_TOKEN_FILE_NAME;
use otti_cli::cli::CommandLine;
use otti_cli::constant::{CLI_PROGRAM_NAME, ENV_CONFIG_FILE, ENV_SERVER_URL, ENV_TOKEN_FILE};
use otti_shared::constant::PRIVATE_FILE_MODE;

use crate::common::constant::{ADMIN_TOKEN_FILE_CONTENT, CLI_SERVER_FLAG, CLI_TOKEN_FILE_FLAG};

/// Binds an IPv4 loopback listener on an ephemeral port and returns it with its
/// port.
pub fn bind_loopback_listener() -> (TcpListener, u16) {
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))
        .expect("bind loopback listener");
    let port = listener.local_addr().expect("listener address").port();
    (listener, port)
}

/// Returns an IPv4 loopback port with no listening socket.
pub fn get_closed_loopback_port() -> u16 {
    let (listener, port) = bind_loopback_listener();
    drop(listener);
    port
}

/// Looks up one test environment variable from the supplied values.
pub fn lookup_test_environment(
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

/// Writes the synthetic admin token fixture into `directory` and returns its
/// path.
pub fn write_test_token_file(directory: &Path) -> PathBuf {
    let path = directory.join(ADMIN_TOKEN_FILE_NAME);
    write_private_test_file(&path, ADMIN_TOKEN_FILE_CONTENT);
    path
}

/// Writes `contents` to `path` with the private file mode.
pub fn write_private_test_file(path: &Path, contents: &str) {
    std::fs::write(path, contents).expect("write private test file");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(PRIVATE_FILE_MODE))
        .expect("set private test file mode");
}

/// Parses a command line with the fake server URL, token path and trailing
/// arguments.
pub fn parse_test_command_line(
    server_url: &str,
    token_path: &Path,
    trailing_arguments: &[&str],
) -> CommandLine {
    let mut arguments = vec![
        CLI_PROGRAM_NAME.to_owned(),
        CLI_SERVER_FLAG.to_owned(),
        server_url.to_owned(),
        CLI_TOKEN_FILE_FLAG.to_owned(),
        token_path.to_string_lossy().into_owned(),
    ];
    arguments.extend(
        trailing_arguments
            .iter()
            .map(|argument| (*argument).to_owned()),
    );
    CommandLine::try_parse_from(arguments).expect("parse test command line")
}

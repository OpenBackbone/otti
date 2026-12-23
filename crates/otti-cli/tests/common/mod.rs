#![allow(dead_code)]

//! Shared helpers for the integration tests.

pub mod constant;
pub mod fake_api;
pub mod fake_probe;

use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use clap::Parser;
use otti_api::constant::{
    ADMIN_TOKEN_FILE_NAME, AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_SEPARATOR,
    PERMISSION_BITS_MASK,
};
use otti_cli::cli::CommandLine;
use otti_cli::constant::{AUTHORIZATION_HEADER_NAME, CLI_PROGRAM_NAME};
use otti_test_support::constant::HTTP_HEADER_NAME_VALUE_SEPARATOR;

use crate::common::constant::{
    ADMIN_TOKEN_FILE_CONTENT, CLI_SERVER_FLAG, CLI_TOKEN_FILE_FLAG, TEST_ADMIN_TOKEN,
};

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

/// Returns the Unix permission bits of `path`.
pub fn get_mode(path: &Path) -> u32 {
    std::fs::metadata(path)
        .expect("path metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS_MASK
}

/// Asserts that `request` carries the test admin bearer token.
pub fn assert_bearer_authorization(request: &str) {
    let expected = [
        AUTHORIZATION_HEADER_NAME,
        HTTP_HEADER_NAME_VALUE_SEPARATOR,
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        TEST_ADMIN_TOKEN,
    ]
    .concat();
    assert!(
        request.contains(&expected),
        "request must carry bearer token"
    );
}

/// Writes the synthetic admin token fixture into `directory` and returns its
/// path.
pub fn write_test_token_file(directory: &Path) -> PathBuf {
    let path = directory.join(ADMIN_TOKEN_FILE_NAME);
    std::fs::write(&path, ADMIN_TOKEN_FILE_CONTENT).expect("write token file");
    path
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

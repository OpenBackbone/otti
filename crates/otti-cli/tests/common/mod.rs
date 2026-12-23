#![allow(dead_code)]

//! Shared helpers for the integration tests.

pub mod constant;
pub mod fake_api;
pub mod fake_probe;

use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::path::{Path, PathBuf};

use clap::Parser;
use otti_api::constant::ADMIN_TOKEN_FILE_NAME;
use otti_cli::cli::CommandLine;
use otti_cli::constant::{CLI_PROGRAM_NAME, PATH_PARENT_DIRECTORY};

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

/// Builds a relative path from `base_directory` to `target_directory`.
pub fn build_relative_path(target_directory: &Path, base_directory: &Path) -> PathBuf {
    let target = target_directory
        .canonicalize()
        .expect("canonicalize target directory");
    let base = base_directory
        .canonicalize()
        .expect("canonicalize base directory");
    let target_components: Vec<_> = target.components().collect();
    let base_components: Vec<_> = base.components().collect();
    let common_length = target_components
        .iter()
        .zip(&base_components)
        .take_while(|(target_component, base_component)| target_component == base_component)
        .count();
    let mut relative_path = PathBuf::new();
    for _ in common_length..base_components.len() {
        relative_path.push(PATH_PARENT_DIRECTORY);
    }
    for component in &target_components[common_length..] {
        relative_path.push(component.as_os_str());
    }
    relative_path
}

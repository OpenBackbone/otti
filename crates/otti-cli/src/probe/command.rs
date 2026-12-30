//! Probe target validation and fixed command builders.

use std::net::{IpAddr, SocketAddr};

use crate::command_runner::ProbeCommand;
use crate::constant::{
    ADB_COMMAND, ADB_CONNECT_COMMAND, ADB_GETPROP_COMMAND, ADB_HOST_PORT_SEPARATOR,
    ADB_MDNS_SERVICES_ARGUMENTS, ADB_MDNS_TARGET_PREFIX, ADB_PORT_MAX, ADB_PORT_MIN,
    ADB_SELECT_DEVICE_FLAG, ADB_SHELL_COMMAND, PING_COMMAND, PING_COUNT_ARGUMENT,
    PING_COUNT_OPTION, PING_WAIT_OPTION, PING6_COMMAND, SSH_BATCH_MODE_OPTION, SSH_COMMAND,
    SSH_CONNECT_TIMEOUT_OPTION, SSH_OPTION_FLAG, SSH_PROBE_SCRIPT,
    SSH_STRICT_HOST_KEY_CHECKING_OPTION, TARGET_OPTION_PREFIX,
};
use crate::ip::parse_ip_literal;

#[cfg(target_os = "macos")]
use crate::constant::PING_WAIT_MILLISECONDS;
#[cfg(not(target_os = "macos"))]
use crate::constant::REACHABILITY_PROBE_TIMEOUT_SECONDS;

use super::ProbeError;

/// Validates a single SSH destination argument.
pub fn validate_ssh_destination(destination: &str) -> Result<(), ProbeError> {
    if destination.is_empty()
        || destination.trim() != destination
        || destination.starts_with(TARGET_OPTION_PREFIX)
        || destination
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err(ProbeError::InvalidSshDestination {
            value: destination.to_owned(),
        });
    }
    Ok(())
}

/// Validates an ADB target as `mdns:<instance>` or `host:port`.
pub fn validate_adb_target(target: &str) -> Result<(), ProbeError> {
    if let Some(instance) = target.strip_prefix(ADB_MDNS_TARGET_PREFIX) {
        if is_safe_adb_target_text(instance) {
            return Ok(());
        }
        return Err(ProbeError::InvalidAdbTarget {
            value: target.to_owned(),
        });
    }
    if is_valid_explicit_adb_target(target) {
        return Ok(());
    }
    Err(ProbeError::InvalidAdbTarget {
        value: target.to_owned(),
    })
}

/// Validates a ping target as an IPv4 or IPv6 literal.
pub fn validate_ping_address(address: &str) -> Result<(), ProbeError> {
    parse_ping_ip_address(address).map(|_| ())
}

/// Validates a TCP target as an IP literal with a nonzero port.
pub fn validate_tcp_target(address: &str, port: u16) -> Result<(), ProbeError> {
    build_tcp_target(address, port).map(|_| ())
}

/// Parses a ping address as an IP literal.
fn parse_ping_ip_address(address: &str) -> Result<IpAddr, ProbeError> {
    parse_ip_literal(address).ok_or_else(|| ProbeError::InvalidPingAddress {
        value: address.to_owned(),
    })
}

/// Builds a socket address from an IP literal and a nonzero port.
pub(super) fn build_tcp_target(address: &str, port: u16) -> Result<SocketAddr, ProbeError> {
    match (parse_ip_literal(address), port != 0) {
        (Some(ip_address), true) => Ok(SocketAddr::new(ip_address, port)),
        _ => Err(ProbeError::InvalidTcpTarget {
            address: address.to_owned(),
            port,
        }),
    }
}

/// Builds the fixed ping reachability probe command for an IP literal.
pub fn build_ping_probe_command(address: &str) -> Result<ProbeCommand, ProbeError> {
    let ip_address = parse_ping_ip_address(address)?;
    let program = match ip_address {
        IpAddr::V4(_) => PING_COMMAND,
        IpAddr::V6(_) => PING6_COMMAND,
    };
    let mut arguments = vec![PING_COUNT_OPTION.to_owned(), PING_COUNT_ARGUMENT.to_owned()];
    append_ping_wait_arguments(&mut arguments, &ip_address);
    arguments.push(address.to_owned());
    Ok(ProbeCommand::new(program, arguments))
}

/// Appends the ping wait option for the platform's ping implementation.
fn append_ping_wait_arguments(arguments: &mut Vec<String>, ip_address: &IpAddr) {
    if let Some(wait_value) = select_ping_wait_value(ip_address) {
        arguments.push(PING_WAIT_OPTION.to_owned());
        arguments.push(wait_value.to_string());
    }
}

/// Selects the ping wait value accepted by the platform's ping implementation.
#[cfg(target_os = "macos")]
fn select_ping_wait_value(ip_address: &IpAddr) -> Option<u64> {
    ip_address.is_ipv4().then_some(PING_WAIT_MILLISECONDS)
}

/// Selects the ping wait value accepted by the platform's ping implementation.
#[cfg(not(target_os = "macos"))]
fn select_ping_wait_value(_ip_address: &IpAddr) -> Option<u64> {
    Some(REACHABILITY_PROBE_TIMEOUT_SECONDS)
}

/// Builds the fixed SSH probe command for a validated destination.
pub fn build_ssh_probe_command(destination: &str) -> Result<ProbeCommand, ProbeError> {
    validate_ssh_destination(destination)?;
    Ok(ProbeCommand::new(
        SSH_COMMAND,
        [
            SSH_OPTION_FLAG,
            SSH_BATCH_MODE_OPTION,
            SSH_OPTION_FLAG,
            SSH_STRICT_HOST_KEY_CHECKING_OPTION,
            SSH_OPTION_FLAG,
            SSH_CONNECT_TIMEOUT_OPTION,
            destination,
            SSH_PROBE_SCRIPT,
        ],
    ))
}

/// Builds the fixed `adb mdns services` listing command.
pub fn build_adb_mdns_services_command() -> ProbeCommand {
    ProbeCommand::new(ADB_COMMAND, ADB_MDNS_SERVICES_ARGUMENTS)
}

/// Builds the fixed ADB property read command for a resolved `host:port`.
pub fn build_adb_probe_command(resolved_target: &str) -> Result<ProbeCommand, ProbeError> {
    validate_resolved_adb_target(resolved_target)?;
    Ok(ProbeCommand::new(
        ADB_COMMAND,
        [
            ADB_SELECT_DEVICE_FLAG,
            resolved_target,
            ADB_SHELL_COMMAND,
            ADB_GETPROP_COMMAND,
        ],
    ))
}

/// Builds the fixed `adb connect` command for a resolved `host:port`.
pub fn build_adb_connect_command(resolved_target: &str) -> Result<ProbeCommand, ProbeError> {
    validate_resolved_adb_target(resolved_target)?;
    Ok(ProbeCommand::new(
        ADB_COMMAND,
        [ADB_CONNECT_COMMAND, resolved_target],
    ))
}

/// Validates a resolved ADB target as an explicit `host:port`.
fn validate_resolved_adb_target(resolved_target: &str) -> Result<(), ProbeError> {
    if resolved_target.starts_with(ADB_MDNS_TARGET_PREFIX)
        || !is_valid_explicit_adb_target(resolved_target)
    {
        return Err(ProbeError::InvalidAdbTarget {
            value: resolved_target.to_owned(),
        });
    }
    Ok(())
}

fn is_safe_adb_target_text(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with(TARGET_OPTION_PREFIX)
        && !value
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
}

pub(super) fn is_valid_explicit_adb_target(target: &str) -> bool {
    let Some((host, port_text)) = target.rsplit_once(ADB_HOST_PORT_SEPARATOR) else {
        return false;
    };
    if !is_safe_adb_target_text(host) {
        return false;
    }
    if port_text.is_empty() || !port_text.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    let Ok(port) = port_text.parse::<u16>() else {
        return false;
    };
    (ADB_PORT_MIN..=ADB_PORT_MAX).contains(&port)
}

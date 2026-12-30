//! Fixed SSH, ADB, ping and TCP probes, their output parsers and the shared
//! bounded command runner.
//!
//! Command builders live in `command` and output parsers in `parse`; the
//! public API stays re-exported here.

mod command;
mod parse;

use std::collections::BTreeMap;
use std::net::TcpStream;
use std::time::Duration;

use uuid::Uuid;

use crate::command_runner::{CommandError, CommandRunner, run_checked_command};
use crate::constant::{ADB_MDNS_TARGET_PREFIX, REACHABILITY_PROBE_TIMEOUT_SECONDS};

use command::build_tcp_target;

pub use command::{
    build_adb_connect_command, build_adb_mdns_services_command, build_adb_probe_command,
    build_ping_probe_command, build_ssh_probe_command, validate_adb_target, validate_ping_address,
    validate_ssh_destination, validate_tcp_target,
};
pub use parse::{
    parse_adb_connect_output, parse_adb_getprop_output, parse_adb_probe_output,
    parse_mac_address_lines, parse_machine_id, parse_product_uuid, parse_serial,
    parse_ssh_probe_output, resolve_adb_mdns_target,
};

/// Evidence read from one device by a probe.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProbeObservation {
    /// Machine ID text read from the device, if any.
    pub machine_id: Option<String>,
    /// Normalized SMBIOS system UUID, best effort.
    pub product_uuid: Option<Uuid>,
    /// Device serial number, best effort.
    pub serial: Option<String>,
    /// Device model, best effort.
    pub model: Option<String>,
    /// Normalized non-loopback MAC addresses, sorted and deduplicated.
    pub mac_addresses: Vec<String>,
    /// Additional device properties read from the probe.
    pub properties: BTreeMap<String, String>,
    /// Whether `otti-agent` is installed on the device.
    pub otti_agent_installed: bool,
}

/// Errors validating a probe target or running a probe command.
#[derive(Debug, thiserror::Error)]
pub enum ProbeError {
    /// The SSH destination is empty, unsafe or not one argument.
    #[error("invalid SSH destination {value:?}")]
    InvalidSshDestination {
        /// The rejected destination.
        value: String,
    },
    /// The ADB target is neither `mdns:<instance>` nor `host:port`.
    #[error("invalid ADB target {value:?}")]
    InvalidAdbTarget {
        /// The rejected target.
        value: String,
    },
    /// The ping target is not an IP literal.
    #[error("invalid ping address {value:?}")]
    InvalidPingAddress {
        /// The rejected address.
        value: String,
    },
    /// The TCP target address is not an IP literal or its port is invalid.
    #[error("invalid TCP target {address:?}:{port}")]
    InvalidTcpTarget {
        /// The rejected address.
        address: String,
        /// The rejected port.
        port: u16,
    },
    /// The ADB mDNS service listing has no entry for the instance.
    #[error("ADB mDNS instance {instance:?} was not found")]
    MdnsInstanceNotFound {
        /// The instance that was not listed.
        instance: String,
    },
    /// Connecting to the resolved ADB target failed.
    #[error("failed to connect ADB target {target:?}: {detail}")]
    AdbConnectFailed {
        /// The resolved ADB target that could not be connected.
        target: String,
        /// The `adb connect` output describing the failure.
        detail: String,
    },
    /// A command run by the probe failed.
    #[error(transparent)]
    Command(#[from] CommandError),
    /// A TCP reachability probe could not connect to its target.
    #[error("TCP probe to {address:?}:{port} failed: {source}")]
    TcpConnectFailed {
        /// The target address.
        address: String,
        /// The target port.
        port: u16,
        /// The underlying connection error.
        #[source]
        source: std::io::Error,
    },
}

/// Fixed SSH probe using the system `ssh` binary.
pub struct SshProbe<'a> {
    runner: &'a dyn CommandRunner,
}

impl<'a> SshProbe<'a> {
    /// Builds an SSH probe that runs commands through `runner`.
    pub fn new(runner: &'a dyn CommandRunner) -> Self {
        Self { runner }
    }

    /// Probes `destination` and returns the parsed observation.
    pub fn probe(&self, destination: &str) -> Result<ProbeObservation, ProbeError> {
        let command = build_ssh_probe_command(destination)?;
        let stdout = run_checked_command(self.runner, &command)?;
        Ok(parse_ssh_probe_output(&stdout))
    }
}

/// Fixed ADB probe using the system `adb` binary.
pub struct AdbProbe<'a> {
    runner: &'a dyn CommandRunner,
}

impl<'a> AdbProbe<'a> {
    /// Builds an ADB probe that runs commands through `runner`.
    pub fn new(runner: &'a dyn CommandRunner) -> Self {
        Self { runner }
    }

    /// Probes `target` and returns the parsed observation.
    pub fn probe(&self, target: &str) -> Result<ProbeObservation, ProbeError> {
        validate_adb_target(target)?;
        let resolved_target = match target.strip_prefix(ADB_MDNS_TARGET_PREFIX) {
            Some(instance) => resolve_mdns_instance(self.runner, instance)?,
            None => target.to_owned(),
        };
        let connect_command = build_adb_connect_command(&resolved_target)?;
        let connect_stdout = run_checked_command(self.runner, &connect_command)?;
        parse_adb_connect_output(&connect_stdout, &resolved_target)?;
        let command = build_adb_probe_command(&resolved_target)?;
        let stdout = run_checked_command(self.runner, &command)?;
        Ok(parse_adb_probe_output(&stdout))
    }
}

/// Fixed ping/ping6 reachability probe using the system `ping` or `ping6`
/// binary.
pub struct PingProbe<'a> {
    runner: &'a dyn CommandRunner,
}

impl<'a> PingProbe<'a> {
    /// Builds a ping probe that runs commands through `runner`.
    pub fn new(runner: &'a dyn CommandRunner) -> Self {
        Self { runner }
    }

    /// Probes `address` and returns an observation on success.
    pub fn probe(&self, address: &str) -> Result<ProbeObservation, ProbeError> {
        let command = build_ping_probe_command(address)?;
        run_checked_command(self.runner, &command)?;
        Ok(ProbeObservation::default())
    }
}

/// Fixed bounded TCP reachability probe using a connection attempt.
pub struct TcpProbe;

impl TcpProbe {
    /// Probes `address` and `port` and returns an observation on success.
    pub fn probe(&self, address: &str, port: u16) -> Result<ProbeObservation, ProbeError> {
        let target = build_tcp_target(address, port)?;
        let timeout = Duration::from_secs(REACHABILITY_PROBE_TIMEOUT_SECONDS);
        TcpStream::connect_timeout(&target, timeout).map_err(|source| {
            ProbeError::TcpConnectFailed {
                address: address.to_owned(),
                port,
                source,
            }
        })?;
        Ok(ProbeObservation::default())
    }
}

fn resolve_mdns_instance(runner: &dyn CommandRunner, instance: &str) -> Result<String, ProbeError> {
    let command = build_adb_mdns_services_command();
    let stdout = run_checked_command(runner, &command)?;
    resolve_adb_mdns_target(&stdout, instance).ok_or_else(|| ProbeError::MdnsInstanceNotFound {
        instance: instance.to_owned(),
    })
}

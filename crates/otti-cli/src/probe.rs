//! Fixed SSH, ADB, ping and TCP probes, their output parsers and the shared
//! bounded command runner.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use otti_api::constant::UNINITIALIZED_MACHINE_ID;
use otti_api::{normalize_mac_address, normalize_smbios_uuid};
use uuid::Uuid;

use crate::constant::{
    ADB_COMMAND, ADB_GETPROP_COMMAND, ADB_HOST_PORT_SEPARATOR, ADB_MDNS_SERVICE_TRAILING_DOT,
    ADB_MDNS_SERVICE_TYPE, ADB_MDNS_SERVICES_ARGUMENTS, ADB_MDNS_SERVICES_FIELD_COUNT,
    ADB_MDNS_SERVICES_FIELD_SEPARATOR, ADB_MDNS_TARGET_PREFIX, ADB_PORT_MAX, ADB_PORT_MIN,
    ADB_PROPERTY_BRACKET_CLOSE, ADB_PROPERTY_BRACKET_OPEN, ADB_PROPERTY_KEY_VALUE_SEPARATOR,
    ADB_PROPERTY_MODEL, ADB_PROPERTY_SERIAL, ADB_SELECT_DEVICE_FLAG, ADB_SHELL_COMMAND,
    PING_COMMAND, PING_COUNT_ARGUMENT, PING_COUNT_OPTION, PING_WAIT_OPTION, PING6_COMMAND,
    PROBE_COMMAND_FAILED_EMPTY_STDERR_MESSAGE, PROBE_COMMAND_TIMEOUT_MESSAGE_PREFIX,
    PROBE_COMMAND_TIMEOUT_SECONDS, PROBE_OUTPUT_FIELD_SEPARATOR, PROBE_PIPE_MISSING_MESSAGE,
    PROBE_PIPE_READER_DISCONNECTED_MESSAGE, PROBE_PROCESS_POLL_INTERVAL_MILLISECONDS,
    REACHABILITY_PROBE_TIMEOUT_SECONDS, SERIAL_PLACEHOLDER_VALUES, SSH_BATCH_MODE_OPTION,
    SSH_COMMAND, SSH_CONNECT_TIMEOUT_OPTION, SSH_OPTION_FLAG, SSH_OUTPUT_MAC_KEY,
    SSH_OUTPUT_MACHINE_ID_KEY, SSH_OUTPUT_OTTI_AGENT_KEY, SSH_OUTPUT_OTTI_AGENT_PRESENT_VALUE,
    SSH_OUTPUT_PRODUCT_SERIAL_KEY, SSH_OUTPUT_PRODUCT_UUID_KEY, SSH_PROBE_SCRIPT,
    SSH_STRICT_HOST_KEY_CHECKING_OPTION, TARGET_OPTION_PREFIX,
};

#[cfg(target_os = "macos")]
use crate::constant::PING_WAIT_MILLISECONDS;

/// Command line passed to a system binary used by a probe or discovery
/// command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeCommand {
    /// Program name, e.g. `ssh`, `adb`, `ping` or a discovery command.
    pub program: String,
    /// Arguments passed to the program.
    pub arguments: Vec<String>,
}

/// Captured output of one probe command.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CommandOutput {
    /// Whether the process exited successfully.
    pub success: bool,
    /// Captured standard output.
    pub stdout: String,
    /// Captured standard error.
    pub stderr: String,
}

/// Runner seam that executes bounded probe and discovery commands without
/// exposing command logic.
pub trait CommandRunner: Send + Sync {
    /// Runs `program` with `arguments` and returns its captured output.
    fn run(&self, program: &str, arguments: &[String]) -> Result<CommandOutput, ProbeError>;
}

/// Command runner that executes system binaries with null stdin under the
/// shared command timeout.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemCommandRunner;

impl CommandRunner for SystemCommandRunner {
    fn run(&self, program: &str, arguments: &[String]) -> Result<CommandOutput, ProbeError> {
        run_bounded_command(
            program,
            arguments,
            Duration::from_secs(PROBE_COMMAND_TIMEOUT_SECONDS),
        )
    }
}

fn run_bounded_command(
    program: &str,
    arguments: &[String],
    timeout: Duration,
) -> Result<CommandOutput, ProbeError> {
    let deadline = Instant::now() + timeout;
    let mut child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout_receiver = spawn_pipe_reader(child.stdout.take())?;
    let stderr_receiver = spawn_pipe_reader(child.stderr.take())?;
    let status = wait_for_child(&mut child, program, deadline)?;
    let stdout = receive_pipe_output(stdout_receiver, program, deadline)?;
    let stderr = receive_pipe_output(stderr_receiver, program, deadline)?;
    Ok(CommandOutput {
        success: status.success(),
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    })
}

fn spawn_pipe_reader<T: Read + Send + 'static>(
    pipe: Option<T>,
) -> Result<Receiver<io::Result<Vec<u8>>>, ProbeError> {
    let mut pipe =
        pipe.ok_or_else(|| ProbeError::Io(io::Error::other(PROBE_PIPE_MISSING_MESSAGE)))?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut contents = Vec::new();
        let result = pipe.read_to_end(&mut contents).map(|_| contents);
        let _ = sender.send(result);
    });
    Ok(receiver)
}

fn wait_for_child(
    child: &mut std::process::Child,
    program: &str,
    deadline: Instant,
) -> Result<std::process::ExitStatus, ProbeError> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(build_timeout_error(program));
        }
        thread::sleep(Duration::from_millis(
            PROBE_PROCESS_POLL_INTERVAL_MILLISECONDS,
        ));
    }
}

fn receive_pipe_output(
    receiver: Receiver<io::Result<Vec<u8>>>,
    program: &str,
    deadline: Instant,
) -> Result<Vec<u8>, ProbeError> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    match receiver.recv_timeout(remaining) {
        Ok(Ok(contents)) => Ok(contents),
        Ok(Err(source)) => Err(ProbeError::Io(source)),
        Err(RecvTimeoutError::Timeout) => Err(build_timeout_error(program)),
        Err(RecvTimeoutError::Disconnected) => Err(ProbeError::Io(io::Error::other(
            PROBE_PIPE_READER_DISCONNECTED_MESSAGE,
        ))),
    }
}

fn build_timeout_error(program: &str) -> ProbeError {
    ProbeError::CommandFailed {
        program: program.to_owned(),
        message: PROBE_COMMAND_TIMEOUT_MESSAGE_PREFIX.to_owned(),
    }
}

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
    /// A probe command exited unsuccessfully or could not be run.
    #[error("probe command {program} failed: {message}")]
    CommandFailed {
        /// The program that failed.
        program: String,
        /// Failure details from the runner or process.
        message: String,
    },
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
    /// Spawning a probe process failed.
    #[error("probe I/O error: {0}")]
    Io(#[from] std::io::Error),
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
        let stdout = run_probe_command(self.runner, &command)?;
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
        let command = build_adb_probe_command(&resolved_target)?;
        let stdout = run_probe_command(self.runner, &command)?;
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
        run_probe_command(self.runner, &command)?;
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

/// Parses an IP address literal.
fn parse_ip_literal(address: &str) -> Option<IpAddr> {
    address.parse::<IpAddr>().ok()
}

/// Parses a ping address as an IP literal.
fn parse_ping_ip_address(address: &str) -> Result<IpAddr, ProbeError> {
    parse_ip_literal(address).ok_or_else(|| ProbeError::InvalidPingAddress {
        value: address.to_owned(),
    })
}

/// Builds a socket address from an IP literal and a nonzero port.
fn build_tcp_target(address: &str, port: u16) -> Result<SocketAddr, ProbeError> {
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
    Ok(ProbeCommand {
        program: program.to_owned(),
        arguments,
    })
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
    Ok(ProbeCommand {
        program: SSH_COMMAND.to_owned(),
        arguments: vec![
            SSH_OPTION_FLAG.to_owned(),
            SSH_BATCH_MODE_OPTION.to_owned(),
            SSH_OPTION_FLAG.to_owned(),
            SSH_STRICT_HOST_KEY_CHECKING_OPTION.to_owned(),
            SSH_OPTION_FLAG.to_owned(),
            SSH_CONNECT_TIMEOUT_OPTION.to_owned(),
            destination.to_owned(),
            SSH_PROBE_SCRIPT.to_owned(),
        ],
    })
}

/// Builds the fixed `adb mdns services` listing command.
pub fn build_adb_mdns_services_command() -> ProbeCommand {
    ProbeCommand {
        program: ADB_COMMAND.to_owned(),
        arguments: ADB_MDNS_SERVICES_ARGUMENTS.map(str::to_owned).to_vec(),
    }
}

/// Builds the fixed ADB property read command for a resolved `host:port`.
pub fn build_adb_probe_command(resolved_target: &str) -> Result<ProbeCommand, ProbeError> {
    if resolved_target.starts_with(ADB_MDNS_TARGET_PREFIX)
        || !is_valid_explicit_adb_target(resolved_target)
    {
        return Err(ProbeError::InvalidAdbTarget {
            value: resolved_target.to_owned(),
        });
    }
    Ok(ProbeCommand {
        program: ADB_COMMAND.to_owned(),
        arguments: vec![
            ADB_SELECT_DEVICE_FLAG.to_owned(),
            resolved_target.to_owned(),
            ADB_SHELL_COMMAND.to_owned(),
            ADB_GETPROP_COMMAND.to_owned(),
        ],
    })
}

/// Resolves an ADB mDNS instance to its `host:port` from `adb mdns services`
/// output.
pub fn resolve_adb_mdns_target(mdns_services_output: &str, instance: &str) -> Option<String> {
    for line in mdns_services_output.lines() {
        let fields: Vec<&str> = line.split(ADB_MDNS_SERVICES_FIELD_SEPARATOR).collect();
        if fields.len() != ADB_MDNS_SERVICES_FIELD_COUNT {
            continue;
        }
        let service_instance = fields[0];
        let service_type = fields[1].trim_end_matches(ADB_MDNS_SERVICE_TRAILING_DOT);
        let target = fields[2];
        if service_instance != instance || service_type != ADB_MDNS_SERVICE_TYPE {
            continue;
        }
        if !is_valid_explicit_adb_target(target) {
            continue;
        }
        return Some(target.to_owned());
    }
    None
}

/// Parses a machine ID value, rejecting empty and uninitialized text.
pub fn parse_machine_id(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.as_bytes() == UNINITIALIZED_MACHINE_ID {
        return None;
    }
    Some(trimmed.to_owned())
}

/// Parses a best-effort SMBIOS product UUID.
pub fn parse_product_uuid(raw: &str) -> Option<Uuid> {
    normalize_smbios_uuid(raw)
}

/// Parses a best-effort device serial, rejecting empty and placeholder text.
pub fn parse_serial(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let is_placeholder = SERIAL_PLACEHOLDER_VALUES
        .iter()
        .any(|placeholder| trimmed.eq_ignore_ascii_case(placeholder));
    if is_placeholder {
        return None;
    }
    Some(trimmed.to_owned())
}

/// Normalizes, sorts and deduplicates non-loopback MAC address lines.
pub fn parse_mac_address_lines(lines: &str) -> Vec<String> {
    let addresses: BTreeSet<String> = lines
        .lines()
        .filter_map(|line| normalize_mac_address(line.trim()))
        .collect();
    addresses.into_iter().collect()
}

/// Parses the key-value output of the fixed SSH probe script.
pub fn parse_ssh_probe_output(output: &str) -> ProbeObservation {
    let mut machine_id = None;
    let mut product_uuid = None;
    let mut serial = None;
    let mut mac_addresses = BTreeSet::new();
    let mut otti_agent_installed = false;
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((key, value)) = trimmed.split_once(PROBE_OUTPUT_FIELD_SEPARATOR) else {
            continue;
        };
        match key.trim() {
            SSH_OUTPUT_MACHINE_ID_KEY => machine_id = parse_machine_id(value),
            SSH_OUTPUT_PRODUCT_UUID_KEY => product_uuid = parse_product_uuid(value),
            SSH_OUTPUT_PRODUCT_SERIAL_KEY => serial = parse_serial(value),
            SSH_OUTPUT_MAC_KEY => {
                if let Some(address) = normalize_mac_address(value.trim()) {
                    mac_addresses.insert(address);
                }
            }
            SSH_OUTPUT_OTTI_AGENT_KEY => {
                otti_agent_installed = value.trim() == SSH_OUTPUT_OTTI_AGENT_PRESENT_VALUE;
            }
            _ => {}
        }
    }
    ProbeObservation {
        machine_id,
        product_uuid,
        serial,
        model: None,
        mac_addresses: mac_addresses.into_iter().collect(),
        properties: BTreeMap::new(),
        otti_agent_installed,
    }
}

/// Parses `adb shell getprop` output into a property map.
pub fn parse_adb_getprop_output(output: &str) -> BTreeMap<String, String> {
    output.lines().filter_map(parse_adb_property_line).collect()
}

/// Builds an ADB observation from `adb shell getprop` output.
pub fn parse_adb_probe_output(output: &str) -> ProbeObservation {
    let properties = parse_adb_getprop_output(output);
    let serial = properties
        .get(ADB_PROPERTY_SERIAL)
        .and_then(|value| parse_serial(value));
    let model = properties
        .get(ADB_PROPERTY_MODEL)
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    ProbeObservation {
        machine_id: None,
        product_uuid: None,
        serial,
        model,
        mac_addresses: Vec::new(),
        properties,
        otti_agent_installed: false,
    }
}

fn is_safe_adb_target_text(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with(TARGET_OPTION_PREFIX)
        && !value
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
}

fn is_valid_explicit_adb_target(target: &str) -> bool {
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

fn resolve_mdns_instance(runner: &dyn CommandRunner, instance: &str) -> Result<String, ProbeError> {
    let command = build_adb_mdns_services_command();
    let stdout = run_probe_command(runner, &command)?;
    resolve_adb_mdns_target(&stdout, instance).ok_or_else(|| ProbeError::MdnsInstanceNotFound {
        instance: instance.to_owned(),
    })
}

fn run_probe_command(
    runner: &dyn CommandRunner,
    command: &ProbeCommand,
) -> Result<String, ProbeError> {
    let output = runner.run(&command.program, &command.arguments)?;
    if !output.success {
        let trimmed_stderr = output.stderr.trim();
        let message = if trimmed_stderr.is_empty() {
            PROBE_COMMAND_FAILED_EMPTY_STDERR_MESSAGE.to_owned()
        } else {
            trimmed_stderr.to_owned()
        };
        return Err(ProbeError::CommandFailed {
            program: command.program.clone(),
            message,
        });
    }
    Ok(output.stdout)
}

fn parse_adb_property_line(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let after_open = trimmed.strip_prefix(ADB_PROPERTY_BRACKET_OPEN)?;
    let (key, after_key) = after_open.split_once(ADB_PROPERTY_BRACKET_CLOSE)?;
    let after_separator = after_key
        .trim()
        .strip_prefix(ADB_PROPERTY_KEY_VALUE_SEPARATOR)?;
    let after_value_open = after_separator
        .trim()
        .strip_prefix(ADB_PROPERTY_BRACKET_OPEN)?;
    let value = after_value_open.strip_suffix(ADB_PROPERTY_BRACKET_CLOSE)?;
    Some((key.trim().to_owned(), value.trim().to_owned()))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::constant::{
        PROBE_COMMAND_TIMEOUT_MESSAGE_PREFIX, PROBE_TEST_COMPLETION_TIMEOUT_MILLISECONDS,
        PROBE_TEST_DESCENDANT_SCRIPT, PROBE_TEST_HUNG_SCRIPT, PROBE_TEST_SHELL_COMMAND_FLAG,
        PROBE_TEST_SHELL_PROGRAM, PROBE_TEST_SUCCESS_OUTPUT, PROBE_TEST_SUCCESS_SCRIPT,
        PROBE_TEST_TIMEOUT_MILLISECONDS,
    };

    fn run_test_script(script: &str, timeout: Duration) -> Result<CommandOutput, ProbeError> {
        let arguments = [PROBE_TEST_SHELL_COMMAND_FLAG.to_owned(), script.to_owned()];
        run_bounded_command(PROBE_TEST_SHELL_PROGRAM, &arguments, timeout)
    }

    #[test]
    fn bounded_command_returns_stdout_on_success() {
        let timeout = Duration::from_millis(PROBE_TEST_COMPLETION_TIMEOUT_MILLISECONDS);
        let output = run_test_script(PROBE_TEST_SUCCESS_SCRIPT, timeout).expect("bounded output");
        assert!(output.success);
        assert_eq!(output.stdout, PROBE_TEST_SUCCESS_OUTPUT);
        assert!(output.stderr.is_empty());
    }

    #[test]
    fn bounded_command_times_out_hung_command() {
        let timeout = Duration::from_millis(PROBE_TEST_TIMEOUT_MILLISECONDS);
        let error = run_test_script(PROBE_TEST_HUNG_SCRIPT, timeout).expect_err("timeout");
        assert_timeout_failure(&error);
    }

    #[test]
    fn bounded_command_times_out_when_descendant_holds_pipe() {
        let timeout = Duration::from_millis(PROBE_TEST_TIMEOUT_MILLISECONDS);
        let error = run_test_script(PROBE_TEST_DESCENDANT_SCRIPT, timeout).expect_err("timeout");
        assert_timeout_failure(&error);
    }

    fn assert_timeout_failure(error: &ProbeError) {
        match error {
            ProbeError::CommandFailed { program, message } => {
                assert_eq!(program, PROBE_TEST_SHELL_PROGRAM);
                assert!(message.starts_with(PROBE_COMMAND_TIMEOUT_MESSAGE_PREFIX));
            }
            other => panic!("unexpected probe error: {other:?}"),
        }
    }
}

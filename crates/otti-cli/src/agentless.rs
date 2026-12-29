//! Enrollment and refresh flows for agentless proxy devices.

use std::io::Write;
use std::path::{Path, PathBuf};

use otti_api::{
    JoinRequest, JoinResponse, JoinTokenCreateRequest, Report, Timestamp, TokenCreateResponse,
};
use serde::Serialize;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::api::{ApiClient, ApiError};
use crate::cli::{EnrollOptions, RefreshOptions};
use crate::command_runner::{CommandRunner, SystemCommandRunner};
use crate::config::CliConfig;
use crate::constant::{
    LINE_TERMINATOR, OUTPUT_FIELD_SEPARATOR, OUTPUT_REFRESH_FAILED_PREFIX, OUTPUT_REFRESHED_PREFIX,
};
use crate::error::CliError;
use crate::inventory::{
    Inventory, InventoryDevice, InventoryError, TransportConfig, get_inventory_device,
    load_inventory,
};
use crate::output::{format_pretty_json, join_output_lines, write_output};
use crate::probe::{AdbProbe, PingProbe, ProbeError, ProbeObservation, SshProbe, TcpProbe};
use crate::proxy::{
    ProxyReporterIdentity, ProxyState, ProxyStateError, build_proxy_report,
    derive_proxy_reporter_identity, resolve_proxy_reporter_identity,
};

/// API operations the agentless flows perform against the Otti server.
pub trait ProxyApi: Send + Sync {
    /// Creates a single-use join token with the admin token.
    fn create_join_token(
        &self,
        admin_token: &str,
        request: &JoinTokenCreateRequest,
    ) -> Result<TokenCreateResponse, ApiError>;

    /// Exchanges a single-use join token for the device's collect token.
    fn exchange_join_token(
        &self,
        join_token: &str,
        request: &JoinRequest,
    ) -> Result<JoinResponse, ApiError>;

    /// Uploads a full proxy report with the device's collect token.
    fn put_report(&self, collect_token: &str, report: &Report) -> Result<(), ApiError>;
}

impl ProxyApi for ApiClient {
    fn create_join_token(
        &self,
        admin_token: &str,
        request: &JoinTokenCreateRequest,
    ) -> Result<TokenCreateResponse, ApiError> {
        ApiClient::create_join_token(self, admin_token, request)
    }

    fn exchange_join_token(
        &self,
        join_token: &str,
        request: &JoinRequest,
    ) -> Result<JoinResponse, ApiError> {
        ApiClient::exchange_join_token(self, join_token, request)
    }

    fn put_report(&self, collect_token: &str, report: &Report) -> Result<(), ApiError> {
        ApiClient::put_report(self, collect_token, report)
    }
}

/// Result of enrolling one inventory device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnrollSummary {
    /// Inventory device name.
    pub name: String,
    /// Reporter ID bound to the stored collect token.
    pub reporter_id: String,
    /// Whether the reporter ID is a persisted weak identity.
    pub identity_weak: bool,
    /// Path of the stored collect token file.
    pub token_path: PathBuf,
}

/// Result of refreshing one enrolled inventory device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RefreshSummary {
    /// Inventory device name.
    pub name: String,
    /// Reporter ID of the refreshed device.
    pub reporter_id: String,
    /// Whether the reporter ID is a persisted weak identity.
    pub identity_weak: bool,
}

/// Failure refreshing one inventory device during an all-device refresh.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RefreshFailure {
    /// Inventory device name.
    pub name: String,
    /// Error message of the failed refresh.
    pub message: String,
}

/// Result of refreshing every inventory device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RefreshReport {
    /// Successfully refreshed devices.
    pub refreshed: Vec<RefreshSummary>,
    /// Devices whose refresh failed.
    pub failed: Vec<RefreshFailure>,
}

/// Errors of the agentless enrollment and refresh flows.
#[derive(Debug, thiserror::Error)]
pub enum AgentlessError {
    /// Loading or validating the inventory failed.
    #[error(transparent)]
    Inventory(#[from] InventoryError),
    /// Reading or writing proxy state failed.
    #[error(transparent)]
    State(#[from] ProxyStateError),
    /// Probing the device failed.
    #[error(transparent)]
    Probe(#[from] ProbeError),
    /// An Otti API call failed.
    #[error(transparent)]
    Api(#[from] ApiError),
    /// The requested device name is not in the inventory.
    #[error("device {name:?} is not in inventory {path}")]
    DeviceNotFound {
        /// Requested device name.
        name: String,
        /// Inventory file that was loaded.
        path: PathBuf,
    },
    /// No collect token is stored for a device that has not been enrolled.
    #[error("no collect token stored for device {name:?} at {path}")]
    MissingCollectToken {
        /// Device name without a stored token.
        name: String,
        /// Path where the collect token was expected.
        path: PathBuf,
    },
    /// The server bound the exchanged join token to another reporter.
    #[error(
        "server bound the collect token to reporter {got}, expected {expected} (token path {token_path})"
    )]
    ReporterIdMismatch {
        /// Reporter ID the CLI derived.
        expected: String,
        /// Reporter ID the server returned.
        got: String,
        /// Path where the server-issued collect token is stored.
        token_path: PathBuf,
    },
    /// Probing now yields a reporter identity different from the enrolled one.
    #[error(
        "device {name:?} reporter identity changed from {expected} to {got}; re-enroll the device"
    )]
    ReporterIdentityChanged {
        /// Inventory device name.
        name: String,
        /// Reporter ID recorded for the enrolled collect token.
        expected: String,
        /// Reporter ID derived from the current probe.
        got: String,
    },
    /// `otti-agent` is installed on the device being enrolled or refreshed.
    #[error("otti-agent is installed on device {name:?}")]
    AgentInstalled {
        /// Inventory device name with an installed agent.
        name: String,
    },
}

/// Enrolls one inventory device with the admin token and pushes its first
/// report.
pub fn enroll_device(
    inventory_path: &Path,
    device_name: &str,
    admin_token: &str,
    state_dir: &Path,
    api: &dyn ProxyApi,
    runner: &dyn CommandRunner,
) -> Result<EnrollSummary, AgentlessError> {
    let inventory = load_inventory(inventory_path)?;
    let device = find_device(&inventory, device_name, inventory_path)?;
    let observation = probe_device(device, runner)?;
    if observation.otti_agent_installed {
        return Err(AgentlessError::AgentInstalled {
            name: device.name.clone(),
        });
    }
    let state = ProxyState::open(state_dir)?;
    let identity = derive_proxy_reporter_identity(&observation, &state, device_name)?;
    let join_token_response =
        api.create_join_token(admin_token, &JoinTokenCreateRequest { ttl_seconds: None })?;
    let join_response = exchange_join_token(
        api,
        &join_token_response.token,
        &identity.reporter_id,
        &state,
        device_name,
    )?;
    state.store_reporter_id(device_name, &join_response.reporter_id.0)?;
    state.store_collect_token(device_name, &join_response.token)?;
    let report = build_current_report(device, &identity);
    api.put_report(&join_response.token, &report)?;
    Ok(EnrollSummary {
        name: device.name.clone(),
        reporter_id: identity.reporter_id,
        identity_weak: identity.identity_weak,
        token_path: state.get_token_path(device_name),
    })
}

/// Refreshes one enrolled inventory device using its stored collect token.
pub fn refresh_device(
    inventory_path: &Path,
    device_name: &str,
    state_dir: &Path,
    api: &dyn ProxyApi,
    runner: &dyn CommandRunner,
) -> Result<RefreshSummary, AgentlessError> {
    let inventory = load_inventory(inventory_path)?;
    let device = find_device(&inventory, device_name, inventory_path)?;
    refresh_inventory_device(device, state_dir, api, runner)
}

/// Refreshes every inventory device and collects per-device failures.
pub fn refresh_all_devices(
    inventory_path: &Path,
    state_dir: &Path,
    api: &dyn ProxyApi,
    runner: &dyn CommandRunner,
) -> Result<RefreshReport, AgentlessError> {
    let inventory = load_inventory(inventory_path)?;
    let mut refreshed = Vec::new();
    let mut failed = Vec::new();
    for device in &inventory.devices {
        match refresh_inventory_device(device, state_dir, api, runner) {
            Ok(summary) => refreshed.push(summary),
            Err(error) => failed.push(RefreshFailure {
                name: device.name.clone(),
                message: error.to_string(),
            }),
        }
    }
    Ok(RefreshReport { refreshed, failed })
}

/// Formats an enrollment summary as pretty JSON or a human-readable line.
pub fn format_enroll_summary(summary: &EnrollSummary, json: bool) -> Result<String, CliError> {
    if json {
        return format_pretty_json(summary);
    }
    let token_path_text = summary.token_path.to_string_lossy();
    let mut line = [
        summary.name.as_str(),
        summary.reporter_id.as_str(),
        token_path_text.as_ref(),
    ]
    .join(OUTPUT_FIELD_SEPARATOR);
    line.push_str(LINE_TERMINATOR);
    Ok(line)
}

/// Formats a refresh report as pretty JSON or human-readable lines.
pub fn format_refresh_report(report: &RefreshReport, json: bool) -> Result<String, CliError> {
    if json {
        return format_pretty_json(report);
    }
    let mut lines: Vec<String> = report
        .refreshed
        .iter()
        .map(|summary| {
            [
                OUTPUT_REFRESHED_PREFIX,
                summary.name.as_str(),
                summary.reporter_id.as_str(),
            ]
            .join(OUTPUT_FIELD_SEPARATOR)
        })
        .collect();
    lines.extend(report.failed.iter().map(|failure| {
        [
            OUTPUT_REFRESH_FAILED_PREFIX,
            failure.name.as_str(),
            failure.message.as_str(),
        ]
        .join(OUTPUT_FIELD_SEPARATOR)
    }));
    Ok(join_output_lines(&lines))
}

/// Runs the `enroll` subcommand and writes its summary to `output`.
pub fn run_enroll(
    options: &EnrollOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let admin_token = config.load_token()?;
    let runner = SystemCommandRunner::default();
    let summary = enroll_device(
        &options.inventory,
        &options.name,
        &admin_token,
        &config.state_dir,
        client,
        &runner,
    )?;
    let text = format_enroll_summary(&summary, options.json)?;
    write_output(output, &text)
}

/// Runs the `refresh` subcommand and writes its report to `output`.
pub fn run_refresh(
    options: &RefreshOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let runner = SystemCommandRunner::default();
    match (options.name.as_deref(), options.all) {
        (Some(name), false) => {
            let summary =
                refresh_device(&options.inventory, name, &config.state_dir, client, &runner)?;
            let report = RefreshReport {
                refreshed: vec![summary],
                failed: Vec::new(),
            };
            let text = format_refresh_report(&report, options.json)?;
            write_output(output, &text)
        }
        (None, true) => {
            let report =
                refresh_all_devices(&options.inventory, &config.state_dir, client, &runner)?;
            let text = format_refresh_report(&report, options.json)?;
            write_output(output, &text)?;
            if report.failed.is_empty() {
                return Ok(());
            }
            Err(CliError::RefreshFailed {
                failed: report.failed.len(),
            })
        }
        _ => Err(CliError::InvalidRefreshSelection),
    }
}

fn refresh_inventory_device(
    device: &InventoryDevice,
    state_dir: &Path,
    api: &dyn ProxyApi,
    runner: &dyn CommandRunner,
) -> Result<RefreshSummary, AgentlessError> {
    let state = ProxyState::open(state_dir)?;
    let collect_token = state.load_collect_token(&device.name)?;
    let Some(collect_token) = collect_token else {
        return Err(AgentlessError::MissingCollectToken {
            name: device.name.clone(),
            path: state.get_token_path(&device.name),
        });
    };
    let recorded_reporter = state.load_reporter_id(&device.name)?;
    let legacy_weak_reporter = match recorded_reporter {
        Some(_) => None,
        None => state.load_existing_weak_identity(&device.name)?,
    };
    let observation = probe_device(device, runner)?;
    if observation.otti_agent_installed {
        return Err(AgentlessError::AgentInstalled {
            name: device.name.clone(),
        });
    }
    let identity = resolve_proxy_reporter_identity(&observation, || {
        state.load_or_generate_weak_identity(&device.name)
    })?;
    let expected_reporter = recorded_reporter.or(legacy_weak_reporter);
    if let Some(expected) = expected_reporter
        && expected != identity.reporter_id
    {
        return Err(AgentlessError::ReporterIdentityChanged {
            name: device.name.clone(),
            expected,
            got: identity.reporter_id,
        });
    }
    let report = build_current_report(device, &identity);
    api.put_report(&collect_token, &report)?;
    if identity.identity_weak {
        state.store_weak_identity(&device.name, &identity.reporter_id)?;
    }
    state.store_reporter_id(&device.name, &identity.reporter_id)?;
    Ok(RefreshSummary {
        name: device.name.clone(),
        reporter_id: identity.reporter_id,
        identity_weak: identity.identity_weak,
    })
}

fn find_device<'a>(
    inventory: &'a Inventory,
    device_name: &str,
    inventory_path: &Path,
) -> Result<&'a InventoryDevice, AgentlessError> {
    get_inventory_device(inventory, device_name).ok_or_else(|| AgentlessError::DeviceNotFound {
        name: device_name.to_owned(),
        path: inventory_path.to_path_buf(),
    })
}

fn probe_device(
    device: &InventoryDevice,
    runner: &dyn CommandRunner,
) -> Result<ProbeObservation, ProbeError> {
    let mut observation = match &device.transport {
        TransportConfig::Ssh { destination } => SshProbe::new(runner).probe(destination)?,
        TransportConfig::Adb { target } => AdbProbe::new(runner).probe(target)?,
        TransportConfig::Ping { address } => PingProbe::new(runner).probe(address)?,
        TransportConfig::Tcp { address, port } => TcpProbe.probe(address, *port)?,
    };
    merge_declared_mac_address(&mut observation, device.mac_address.as_deref());
    Ok(observation)
}

/// Adds the inventory's declared MAC address to the observation, keeping the
/// list sorted and unique.
fn merge_declared_mac_address(observation: &mut ProbeObservation, mac_address: Option<&str>) {
    let Some(mac_address) = mac_address else {
        return;
    };
    observation.mac_addresses.push(mac_address.to_owned());
    observation.mac_addresses.sort();
    observation.mac_addresses.dedup();
}

fn exchange_join_token(
    api: &dyn ProxyApi,
    join_token: &str,
    expected_reporter_id: &str,
    state: &ProxyState,
    device_name: &str,
) -> Result<JoinResponse, AgentlessError> {
    let request = JoinRequest {
        identity_hash: expected_reporter_id.to_owned(),
    };
    let response = api.exchange_join_token(join_token, &request)?;
    if response.reporter_id.0 != expected_reporter_id {
        state.store_reporter_id(device_name, &response.reporter_id.0)?;
        state.store_collect_token(device_name, &response.token)?;
        return Err(AgentlessError::ReporterIdMismatch {
            expected: expected_reporter_id.to_owned(),
            got: response.reporter_id.0,
            token_path: state.get_token_path(device_name),
        });
    }
    Ok(response)
}

fn build_current_report(device: &InventoryDevice, identity: &ProxyReporterIdentity) -> Report {
    build_proxy_report(
        device,
        identity,
        Uuid::new_v4(),
        Timestamp(OffsetDateTime::now_utc()),
    )
}

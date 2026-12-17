//! Enrollment and refresh flows for agentless proxy devices.

use std::io::Write;
use std::path::{Path, PathBuf};

use otti_api::{JoinRequest, JoinResponse, JoinTokenCreateRequest, Report, TokenCreateResponse};
use serde::Serialize;

use crate::api::{ApiClient, ApiError};
use crate::cli::{EnrollOptions, RefreshOptions};
use crate::config::CliConfig;
use crate::error::CliError;
use crate::inventory::InventoryError;
use crate::probe::{CommandRunner, ProbeError};
use crate::proxy::ProxyStateError;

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
    #[error("server bound the collect token to reporter {got}, expected {expected}")]
    ReporterIdMismatch {
        /// Reporter ID the CLI derived.
        expected: String,
        /// Reporter ID the server returned.
        got: String,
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
    let _ = (
        inventory_path,
        device_name,
        admin_token,
        state_dir,
        api,
        runner,
    );
    todo!()
}

/// Refreshes one enrolled inventory device using its stored collect token.
pub fn refresh_device(
    inventory_path: &Path,
    device_name: &str,
    state_dir: &Path,
    api: &dyn ProxyApi,
    runner: &dyn CommandRunner,
) -> Result<RefreshSummary, AgentlessError> {
    let _ = (inventory_path, device_name, state_dir, api, runner);
    todo!()
}

/// Refreshes every inventory device and collects per-device failures.
pub fn refresh_all_devices(
    inventory_path: &Path,
    state_dir: &Path,
    api: &dyn ProxyApi,
    runner: &dyn CommandRunner,
) -> Result<RefreshReport, AgentlessError> {
    let _ = (inventory_path, state_dir, api, runner);
    todo!()
}

/// Formats an enrollment summary as pretty JSON or a human-readable line.
pub fn format_enroll_summary(summary: &EnrollSummary, json: bool) -> Result<String, CliError> {
    let _ = (summary, json);
    todo!()
}

/// Formats a refresh report as pretty JSON or human-readable lines.
pub fn format_refresh_report(report: &RefreshReport, json: bool) -> Result<String, CliError> {
    let _ = (report, json);
    todo!()
}

/// Runs the `enroll` subcommand and writes its summary to `output`.
pub fn run_enroll(
    options: &EnrollOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let _ = (options, config, client, output);
    todo!()
}

/// Runs the `refresh` subcommand and writes its report to `output`.
pub fn run_refresh(
    options: &RefreshOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let _ = (options, config, client, output);
    todo!()
}

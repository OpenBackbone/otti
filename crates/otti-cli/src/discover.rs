//! Read-only host network discovery for `otti discover`.
//!
//! Platform parsers, source definitions and report formatting live in
//! submodules; the public API stays re-exported here.

mod format;
mod parse;
mod sources;

use std::io::Write;

use serde::{Deserialize, Serialize};

use crate::cli::DiscoverOptions;
use crate::command_runner::{CommandRunner, SystemCommandRunner};
use crate::error::CliError;

use sources::discover_sources;

pub use format::format_discover_report;
pub use parse::{parse_default_gateways, parse_dns_resolvers, parse_neighbours};
pub use sources::build_discover_commands;

/// Operating system platform whose discovery commands are used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverPlatform {
    /// macOS discovery commands.
    Macos,
    /// Linux discovery commands.
    Linux,
}

/// Address family of a discovered gateway, resolver or neighbour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddressFamily {
    /// IPv4 address.
    Ipv4,
    /// IPv6 address.
    Ipv6,
}

/// One default gateway read from the host routing table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefaultGateway {
    /// Gateway address.
    pub gateway: String,
    /// Interface carrying the default route.
    pub interface: String,
    /// Address family of the gateway.
    pub family: AddressFamily,
}

/// One neighbour-cache entry read from the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Neighbour {
    /// Neighbour IP address.
    pub address: String,
    /// Normalized MAC address via `otti_api::normalize_mac_address`, or `None`
    /// when the entry is incomplete.
    pub mac_address: Option<String>,
    /// Interface the neighbour was seen on.
    pub interface: String,
    /// Address family of the neighbour address.
    pub family: AddressFamily,
}

/// Host network facts reported by `otti discover`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoverReport {
    /// Platform whose commands produced the report.
    pub platform: DiscoverPlatform,
    /// Default gateways.
    pub default_gateways: Vec<DefaultGateway>,
    /// DNS resolver addresses.
    pub dns_resolvers: Vec<String>,
    /// Neighbour-cache entries.
    pub neighbours: Vec<Neighbour>,
    /// Non-fatal failures of individual sources.
    pub warnings: Vec<String>,
}

/// Resolves the discovery platform for the host the CLI runs on.
pub fn resolve_discover_platform() -> DiscoverPlatform {
    if cfg!(target_os = "macos") {
        return DiscoverPlatform::Macos;
    }
    DiscoverPlatform::Linux
}

/// Reads host network facts through `runner`.
pub fn discover_host_facts(runner: &dyn CommandRunner) -> DiscoverReport {
    discover_host_facts_for_platform(resolve_discover_platform(), runner)
}

/// Reads host network facts for `platform` through `runner`.
pub fn discover_host_facts_for_platform(
    platform: DiscoverPlatform,
    runner: &dyn CommandRunner,
) -> DiscoverReport {
    discover_sources(platform, runner).report
}

/// Runs the `discover` subcommand and writes host network facts to `output`.
pub fn run_discover(options: &DiscoverOptions, output: &mut dyn Write) -> Result<(), CliError> {
    let platform = resolve_discover_platform();
    let runner = SystemCommandRunner::default();
    run_discover_with_runner(options, output, platform, &runner)
}

/// Runs host discovery for `platform` through `runner` and writes its report
/// to `output`.
pub fn run_discover_with_runner(
    options: &DiscoverOptions,
    output: &mut dyn Write,
    platform: DiscoverPlatform,
    runner: &dyn CommandRunner,
) -> Result<(), CliError> {
    let outcome = discover_sources(platform, runner);
    let text = format_discover_report(&outcome.report, options.json)?;
    output.write_all(text.as_bytes())?;
    if outcome.any_source_succeeded {
        return Ok(());
    }
    Err(CliError::DiscoverFailed)
}

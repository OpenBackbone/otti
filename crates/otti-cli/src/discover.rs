//! Read-only host network discovery for `otti discover`.

use std::io::Write;

use serde::Serialize;

use crate::cli::DiscoverOptions;
use crate::error::CliError;
use crate::probe::{CommandRunner, ProbeCommand};

/// Operating system platform whose discovery commands are used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverPlatform {
    /// macOS discovery commands.
    Macos,
    /// Linux discovery commands.
    Linux,
}

/// Address family of a discovered gateway, resolver or neighbour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AddressFamily {
    /// IPv4 address.
    Ipv4,
    /// IPv6 address.
    Ipv6,
}

/// One default gateway read from the host routing table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DefaultGateway {
    /// Gateway address.
    pub gateway: String,
    /// Interface carrying the default route.
    pub interface: String,
    /// Address family of the gateway.
    pub family: AddressFamily,
}

/// One neighbour-cache entry read from the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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
    todo!("resolve the current discovery platform")
}

/// Builds the read-only discovery commands for `platform`.
pub fn build_discover_commands(platform: DiscoverPlatform) -> Vec<ProbeCommand> {
    let _ = platform;
    todo!("select read-only discovery commands for the platform")
}

/// Parses default gateways from one platform's command output.
pub fn parse_default_gateways(platform: DiscoverPlatform, output: &str) -> Vec<DefaultGateway> {
    let _ = (platform, output);
    todo!("parse default gateways")
}

/// Parses DNS resolvers from one platform's command output.
pub fn parse_dns_resolvers(platform: DiscoverPlatform, output: &str) -> Vec<String> {
    let _ = (platform, output);
    todo!("parse DNS resolvers")
}

/// Parses neighbour-cache entries from one platform's command output.
pub fn parse_neighbours(platform: DiscoverPlatform, output: &str) -> Vec<Neighbour> {
    let _ = (platform, output);
    todo!("parse neighbour-cache entries")
}

/// Reads host network facts through `runner`.
pub fn discover_host_facts(runner: &dyn CommandRunner) -> DiscoverReport {
    let _ = runner;
    todo!("read host network facts")
}

/// Formats a discovery report as pretty JSON or human-readable sections,
/// reusing the existing output formatting helpers.
pub fn format_discover_report(report: &DiscoverReport, json: bool) -> Result<String, CliError> {
    let _ = (report, json);
    todo!("format host network discovery output")
}

/// Runs the `discover` subcommand and writes host network facts to `output`.
pub fn run_discover(options: &DiscoverOptions, output: &mut dyn Write) -> Result<(), CliError> {
    let _ = (options, output);
    todo!("discover host network facts without server configuration")
}

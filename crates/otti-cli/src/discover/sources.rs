//! Discovery source definitions and command execution.

use std::collections::BTreeSet;

use crate::command_runner::{CommandRunner, ProbeCommand, run_checked_command};
use crate::constant::{
    ARP_COMMAND, CAT_COMMAND, DISCOVER_SHOW_ALL_ARGUMENT, DISCOVER_SOURCE_DEFAULT_GATEWAYS,
    DISCOVER_SOURCE_DNS_RESOLVERS, DISCOVER_SOURCE_IPV4_DEFAULT_GATEWAYS,
    DISCOVER_SOURCE_IPV4_NEIGHBOURS, DISCOVER_SOURCE_IPV6_DEFAULT_GATEWAYS,
    DISCOVER_SOURCE_IPV6_NEIGHBOURS, DISCOVER_WARNING_FAILURE_SEPARATOR, IP_COMMAND,
    IP_ROUTE_DEFAULT_ARGUMENTS, IP4_NEIGH_ARGUMENTS, IP6_NEIGH_ARGUMENTS,
    IP6_ROUTE_DEFAULT_ARGUMENTS, NDP_COMMAND, NETSTAT_COMMAND, NETSTAT_ROUTE_ARGUMENT,
    OUTPUT_FIELD_LABEL_SEPARATOR, OUTPUT_FIELD_SEPARATOR, RESOLV_CONF_PATH, RESOLVECTL_COMMAND,
    RESOLVECTL_STATUS_ARGUMENT, ROUTE_COMMAND, ROUTE_NUMERIC_ARGUMENT, SCUTIL_COMMAND,
    SCUTIL_DNS_ARGUMENT,
};

use super::parse::{
    parse_default_gateways, parse_dns_resolvers, parse_neighbours, sort_and_deduplicate_gateways,
    sort_and_deduplicate_neighbours,
};
use super::{DiscoverPlatform, DiscoverReport};

#[derive(Debug, Clone, Copy)]
enum DiscoverSourceKind {
    DefaultGateways,
    DnsResolvers,
    Neighbours,
}

struct DiscoverSource {
    label: &'static str,
    kind: DiscoverSourceKind,
    commands: Vec<ProbeCommand>,
}

impl DiscoverSource {
    fn new(label: &'static str, kind: DiscoverSourceKind, commands: Vec<ProbeCommand>) -> Self {
        Self {
            label,
            kind,
            commands,
        }
    }
}

pub(super) struct DiscoverOutcome {
    pub(super) report: DiscoverReport,
    pub(super) any_source_succeeded: bool,
}

/// Builds the read-only discovery commands for `platform`.
pub fn build_discover_commands(platform: DiscoverPlatform) -> Vec<ProbeCommand> {
    build_discover_sources(platform)
        .into_iter()
        .flat_map(|source| source.commands)
        .collect()
}

fn build_discover_sources(platform: DiscoverPlatform) -> Vec<DiscoverSource> {
    match platform {
        DiscoverPlatform::Macos => build_macos_discover_sources(),
        DiscoverPlatform::Linux => build_linux_discover_sources(),
    }
}

fn build_macos_discover_sources() -> Vec<DiscoverSource> {
    vec![
        DiscoverSource::new(
            DISCOVER_SOURCE_DEFAULT_GATEWAYS,
            DiscoverSourceKind::DefaultGateways,
            vec![ProbeCommand::new(NETSTAT_COMMAND, [NETSTAT_ROUTE_ARGUMENT])],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_DNS_RESOLVERS,
            DiscoverSourceKind::DnsResolvers,
            vec![ProbeCommand::new(SCUTIL_COMMAND, [SCUTIL_DNS_ARGUMENT])],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV4_NEIGHBOURS,
            DiscoverSourceKind::Neighbours,
            vec![ProbeCommand::new(ARP_COMMAND, [DISCOVER_SHOW_ALL_ARGUMENT])],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV6_NEIGHBOURS,
            DiscoverSourceKind::Neighbours,
            vec![ProbeCommand::new(NDP_COMMAND, [DISCOVER_SHOW_ALL_ARGUMENT])],
        ),
    ]
}

fn build_linux_discover_sources() -> Vec<DiscoverSource> {
    vec![
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV4_DEFAULT_GATEWAYS,
            DiscoverSourceKind::DefaultGateways,
            vec![
                ProbeCommand::new(IP_COMMAND, IP_ROUTE_DEFAULT_ARGUMENTS),
                ProbeCommand::new(ROUTE_COMMAND, [ROUTE_NUMERIC_ARGUMENT]),
            ],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV6_DEFAULT_GATEWAYS,
            DiscoverSourceKind::DefaultGateways,
            vec![ProbeCommand::new(IP_COMMAND, IP6_ROUTE_DEFAULT_ARGUMENTS)],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_DNS_RESOLVERS,
            DiscoverSourceKind::DnsResolvers,
            vec![
                ProbeCommand::new(RESOLVECTL_COMMAND, [RESOLVECTL_STATUS_ARGUMENT]),
                ProbeCommand::new(CAT_COMMAND, [RESOLV_CONF_PATH]),
            ],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV4_NEIGHBOURS,
            DiscoverSourceKind::Neighbours,
            vec![
                ProbeCommand::new(IP_COMMAND, IP4_NEIGH_ARGUMENTS),
                ProbeCommand::new(ARP_COMMAND, [DISCOVER_SHOW_ALL_ARGUMENT]),
            ],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV6_NEIGHBOURS,
            DiscoverSourceKind::Neighbours,
            vec![ProbeCommand::new(IP_COMMAND, IP6_NEIGH_ARGUMENTS)],
        ),
    ]
}

pub(super) fn discover_sources(
    platform: DiscoverPlatform,
    runner: &dyn CommandRunner,
) -> DiscoverOutcome {
    let mut gateways = Vec::new();
    let mut dns_resolvers = BTreeSet::new();
    let mut neighbours = Vec::new();
    let mut warnings = Vec::new();
    let mut any_source_succeeded = false;
    for source in build_discover_sources(platform) {
        match run_discover_source(runner, &source) {
            Ok(output) => {
                any_source_succeeded = true;
                match source.kind {
                    DiscoverSourceKind::DefaultGateways => {
                        gateways.extend(parse_default_gateways(platform, &output));
                    }
                    DiscoverSourceKind::DnsResolvers => {
                        dns_resolvers.extend(parse_dns_resolvers(platform, &output));
                    }
                    DiscoverSourceKind::Neighbours => {
                        neighbours.extend(parse_neighbours(platform, &output));
                    }
                }
            }
            Err(failure_details) => {
                warnings.push(build_discover_warning(source.label, &failure_details));
            }
        }
    }
    sort_and_deduplicate_gateways(&mut gateways);
    sort_and_deduplicate_neighbours(&mut neighbours);
    DiscoverOutcome {
        report: DiscoverReport {
            platform,
            default_gateways: gateways,
            dns_resolvers: dns_resolvers.into_iter().collect(),
            neighbours,
            warnings,
        },
        any_source_succeeded,
    }
}

fn run_discover_source(
    runner: &dyn CommandRunner,
    source: &DiscoverSource,
) -> Result<String, Vec<String>> {
    let mut failure_details = Vec::new();
    for command in &source.commands {
        match run_checked_command(runner, command) {
            Ok(output) => return Ok(output),
            Err(error) => failure_details.push(error.to_string()),
        }
    }
    Err(failure_details)
}

fn build_discover_warning(source_label: &str, failure_details: &[String]) -> String {
    let sanitized_details: Vec<String> = failure_details
        .iter()
        .map(|detail| sanitize_warning_detail(detail))
        .collect();
    let joined_details = sanitized_details.join(DISCOVER_WARNING_FAILURE_SEPARATOR);
    [
        source_label,
        OUTPUT_FIELD_LABEL_SEPARATOR,
        joined_details.as_str(),
    ]
    .concat()
}

fn sanitize_warning_detail(detail: &str) -> String {
    detail
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(OUTPUT_FIELD_SEPARATOR)
}

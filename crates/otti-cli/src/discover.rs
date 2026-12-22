//! Read-only host network discovery for `otti discover`.

use std::collections::BTreeSet;
use std::io::Write;
use std::net::{IpAddr, Ipv4Addr};

use otti_api::{is_broadcast_or_multicast_mac_address, normalize_mac_address};
use serde::{Deserialize, Serialize};

use crate::cli::DiscoverOptions;
use crate::command_runner::{
    CommandRunner, ProbeCommand, SystemCommandRunner, run_checked_command,
};
use crate::constant::{
    ARP_COMMAND, CAT_COMMAND, DISCOVER_ARP_ADDRESS_PREFIX, DISCOVER_ARP_ADDRESS_SUFFIX,
    DISCOVER_AT_KEYWORD, DISCOVER_AWDL_INTERFACE_PREFIX, DISCOVER_COLON_SEPARATOR,
    DISCOVER_DEFAULT_ROUTE_KEYWORD, DISCOVER_DEV_KEYWORD, DISCOVER_IPV6_ZONE_SEPARATOR,
    DISCOVER_LEGACY_DEFAULT_DESTINATION, DISCOVER_LLADDR_KEYWORD, DISCOVER_LLW_INTERFACE_PREFIX,
    DISCOVER_LOOPBACK_INTERFACE_PREFIX, DISCOVER_MAC_OCTET_COUNT, DISCOVER_MAC_OCTET_PADDING_DIGIT,
    DISCOVER_NETSTAT_INTERNET_SECTION, DISCOVER_NETSTAT_INTERNET6_SECTION, DISCOVER_ON_KEYWORD,
    DISCOVER_PERMANENT_KEYWORD, DISCOVER_RESOLV_CONF_COMMENT_MARKERS,
    DISCOVER_RESOLV_CONF_NAMESERVER_KEYWORD, DISCOVER_RESOLVECTL_CURRENT_DNS_SERVER_PREFIX,
    DISCOVER_RESOLVECTL_DNS_SERVERS_PREFIX, DISCOVER_SCUTIL_NAMESERVER_PREFIX,
    DISCOVER_SCUTIL_NAMESERVER_SUFFIX, DISCOVER_SHOW_ALL_ARGUMENT,
    DISCOVER_SOURCE_DEFAULT_GATEWAYS, DISCOVER_SOURCE_DNS_RESOLVERS,
    DISCOVER_SOURCE_IPV4_DEFAULT_GATEWAYS, DISCOVER_SOURCE_IPV4_NEIGHBOURS,
    DISCOVER_SOURCE_IPV6_DEFAULT_GATEWAYS, DISCOVER_SOURCE_IPV6_NEIGHBOURS, DISCOVER_VIA_KEYWORD,
    DISCOVER_WARNING_FAILURE_SEPARATOR, IP_COMMAND, IP_ROUTE_DEFAULT_ARGUMENTS,
    IP4_NEIGH_ARGUMENTS, IP6_NEIGH_ARGUMENTS, IP6_ROUTE_DEFAULT_ARGUMENTS, NDP_COMMAND,
    NETSTAT_COMMAND, NETSTAT_ROUTE_ARGUMENT, OUTPUT_DISCOVER_DEFAULT_GATEWAYS_LABEL,
    OUTPUT_DISCOVER_DNS_RESOLVERS_LABEL, OUTPUT_DISCOVER_FAMILY_IPV4, OUTPUT_DISCOVER_FAMILY_IPV6,
    OUTPUT_DISCOVER_NEIGHBOURS_LABEL, OUTPUT_DISCOVER_NONE_PLACEHOLDER,
    OUTPUT_DISCOVER_PLATFORM_LABEL, OUTPUT_DISCOVER_PLATFORM_LINUX, OUTPUT_DISCOVER_PLATFORM_MACOS,
    OUTPUT_DISCOVER_WARNINGS_LABEL, OUTPUT_FIELD_LABEL_SEPARATOR, OUTPUT_FIELD_SEPARATOR,
    OUTPUT_STEP_SEPARATOR, RESOLV_CONF_PATH, RESOLVECTL_COMMAND, RESOLVECTL_STATUS_ARGUMENT,
    ROUTE_COMMAND, ROUTE_NUMERIC_ARGUMENT, SCUTIL_COMMAND, SCUTIL_DNS_ARGUMENT,
};
use crate::error::CliError;
use crate::ip::parse_ip_literal;
use crate::output::{format_pretty_json, join_output_lines};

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

struct DiscoverOutcome {
    report: DiscoverReport,
    any_source_succeeded: bool,
}

/// Resolves the discovery platform for the host the CLI runs on.
pub fn resolve_discover_platform() -> DiscoverPlatform {
    if cfg!(target_os = "macos") {
        return DiscoverPlatform::Macos;
    }
    DiscoverPlatform::Linux
}

/// Builds the read-only discovery commands for `platform`.
pub fn build_discover_commands(platform: DiscoverPlatform) -> Vec<ProbeCommand> {
    build_discover_sources(platform)
        .into_iter()
        .flat_map(|source| source.commands)
        .collect()
}

/// Parses default gateways from one platform's command output.
pub fn parse_default_gateways(platform: DiscoverPlatform, output: &str) -> Vec<DefaultGateway> {
    let mut gateways = match platform {
        DiscoverPlatform::Macos => parse_macos_default_gateways(output),
        DiscoverPlatform::Linux => parse_linux_default_gateways(output),
    };
    sort_and_deduplicate_gateways(&mut gateways);
    gateways
}

/// Parses DNS resolvers from one platform's command output.
pub fn parse_dns_resolvers(platform: DiscoverPlatform, output: &str) -> Vec<String> {
    let mut resolvers = BTreeSet::new();
    match platform {
        DiscoverPlatform::Macos => collect_macos_dns_resolvers(output, &mut resolvers),
        DiscoverPlatform::Linux => collect_linux_dns_resolvers(output, &mut resolvers),
    }
    resolvers.into_iter().collect()
}

/// Parses neighbour-cache entries from one platform's command output.
pub fn parse_neighbours(platform: DiscoverPlatform, output: &str) -> Vec<Neighbour> {
    let mut neighbours = Vec::new();
    for line in output.lines() {
        let parsed = match platform {
            DiscoverPlatform::Macos => parse_macos_neighbour_line(line),
            DiscoverPlatform::Linux => parse_linux_neighbour_line(line),
        };
        if let Some(neighbour) = parsed {
            neighbours.push(neighbour);
        }
    }
    sort_and_deduplicate_neighbours(&mut neighbours);
    neighbours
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

/// Formats a discovery report as pretty JSON or human-readable sections,
/// reusing the existing output formatting helpers.
pub fn format_discover_report(report: &DiscoverReport, json: bool) -> Result<String, CliError> {
    if json {
        return format_pretty_json(report);
    }
    let mut lines = vec![
        [
            OUTPUT_DISCOVER_PLATFORM_LABEL,
            OUTPUT_FIELD_LABEL_SEPARATOR,
            format_discover_platform(report.platform),
        ]
        .concat(),
    ];
    let gateway_lines: Vec<String> = report
        .default_gateways
        .iter()
        .map(format_default_gateway_line)
        .collect();
    append_discover_section(
        &mut lines,
        OUTPUT_DISCOVER_DEFAULT_GATEWAYS_LABEL,
        &gateway_lines,
    );
    append_discover_section(
        &mut lines,
        OUTPUT_DISCOVER_DNS_RESOLVERS_LABEL,
        &report.dns_resolvers,
    );
    let neighbour_lines: Vec<String> = report
        .neighbours
        .iter()
        .map(format_neighbour_line)
        .collect();
    append_discover_section(
        &mut lines,
        OUTPUT_DISCOVER_NEIGHBOURS_LABEL,
        &neighbour_lines,
    );
    append_discover_section(&mut lines, OUTPUT_DISCOVER_WARNINGS_LABEL, &report.warnings);
    Ok(join_output_lines(&lines))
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

fn discover_sources(platform: DiscoverPlatform, runner: &dyn CommandRunner) -> DiscoverOutcome {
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

fn format_discover_platform(platform: DiscoverPlatform) -> &'static str {
    match platform {
        DiscoverPlatform::Macos => OUTPUT_DISCOVER_PLATFORM_MACOS,
        DiscoverPlatform::Linux => OUTPUT_DISCOVER_PLATFORM_LINUX,
    }
}

fn format_address_family(family: AddressFamily) -> &'static str {
    match family {
        AddressFamily::Ipv4 => OUTPUT_DISCOVER_FAMILY_IPV4,
        AddressFamily::Ipv6 => OUTPUT_DISCOVER_FAMILY_IPV6,
    }
}

fn format_default_gateway_line(gateway: &DefaultGateway) -> String {
    [
        gateway.gateway.as_str(),
        OUTPUT_FIELD_SEPARATOR,
        gateway.interface.as_str(),
        OUTPUT_FIELD_SEPARATOR,
        format_address_family(gateway.family),
    ]
    .concat()
}

fn format_neighbour_line(neighbour: &Neighbour) -> String {
    [
        neighbour.address.as_str(),
        OUTPUT_FIELD_SEPARATOR,
        neighbour.interface.as_str(),
        OUTPUT_FIELD_SEPARATOR,
        format_address_family(neighbour.family),
        OUTPUT_FIELD_SEPARATOR,
        neighbour
            .mac_address
            .as_deref()
            .unwrap_or(OUTPUT_DISCOVER_NONE_PLACEHOLDER),
    ]
    .concat()
}

fn append_discover_section(lines: &mut Vec<String>, label: &str, entries: &[String]) {
    lines.push([label, OUTPUT_STEP_SEPARATOR].concat());
    if entries.is_empty() {
        lines.push(OUTPUT_DISCOVER_NONE_PLACEHOLDER.to_owned());
        return;
    }
    lines.extend(entries.iter().cloned());
}

fn parse_macos_default_gateways(output: &str) -> Vec<DefaultGateway> {
    let mut gateways = Vec::new();
    let mut in_routing_section = false;
    for line in output.lines() {
        let trimmed = line.trim();
        match trimmed {
            DISCOVER_NETSTAT_INTERNET_SECTION | DISCOVER_NETSTAT_INTERNET6_SECTION => {
                in_routing_section = true;
                continue;
            }
            _ => {}
        }
        if !in_routing_section {
            continue;
        }
        if let Some(gateway) = parse_macos_default_gateway_line(trimmed) {
            gateways.push(gateway);
        }
    }
    gateways
}

fn parse_macos_default_gateway_line(line: &str) -> Option<DefaultGateway> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 4 || fields[0] != DISCOVER_DEFAULT_ROUTE_KEYWORD {
        return None;
    }
    let gateway = parse_discovered_address(fields[1])?;
    let interface = fields[3];
    if is_skipped_interface(interface) {
        return None;
    }
    Some(DefaultGateway {
        gateway: gateway.address,
        interface: interface.to_owned(),
        family: gateway.family,
    })
}

fn parse_linux_default_gateways(output: &str) -> Vec<DefaultGateway> {
    let mut gateways = Vec::new();
    for line in output.lines() {
        let parsed = parse_linux_ip_route_default_line(line)
            .or_else(|| parse_linux_legacy_route_default_line(line));
        if let Some(gateway) = parsed {
            gateways.push(gateway);
        }
    }
    gateways
}

fn parse_linux_ip_route_default_line(line: &str) -> Option<DefaultGateway> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.first().copied() != Some(DISCOVER_DEFAULT_ROUTE_KEYWORD) {
        return None;
    }
    let gateway_token = find_keyword_value(&fields, DISCOVER_VIA_KEYWORD)?;
    let interface = find_keyword_value(&fields, DISCOVER_DEV_KEYWORD)?;
    let gateway = parse_discovered_address(gateway_token)?;
    if is_skipped_interface(interface) {
        return None;
    }
    Some(DefaultGateway {
        gateway: gateway.address,
        interface: interface.to_owned(),
        family: gateway.family,
    })
}

fn parse_linux_legacy_route_default_line(line: &str) -> Option<DefaultGateway> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 3 || fields[0] != DISCOVER_LEGACY_DEFAULT_DESTINATION {
        return None;
    }
    let gateway = parse_discovered_address(fields[1])?;
    let interface = fields[fields.len() - 1];
    if is_skipped_interface(interface) {
        return None;
    }
    Some(DefaultGateway {
        gateway: gateway.address,
        interface: interface.to_owned(),
        family: gateway.family,
    })
}

fn find_keyword_value<'a>(fields: &[&'a str], keyword: &str) -> Option<&'a str> {
    fields
        .windows(2)
        .find(|pair| pair[0] == keyword)
        .map(|pair| pair[1])
}

struct DiscoveredAddress {
    address: String,
    family: AddressFamily,
}

fn parse_discovered_address(raw: &str) -> Option<DiscoveredAddress> {
    let ip_address = parse_usable_ip(raw)?;
    let family = match ip_address {
        IpAddr::V4(_) => AddressFamily::Ipv4,
        IpAddr::V6(_) => AddressFamily::Ipv6,
    };
    Some(DiscoveredAddress {
        address: ip_address.to_string(),
        family,
    })
}

fn collect_macos_dns_resolvers(output: &str, resolvers: &mut BTreeSet<String>) {
    for line in output.lines() {
        if let Some(resolver) = parse_macos_nameserver_line(line) {
            resolvers.insert(resolver);
        }
    }
}

fn parse_macos_nameserver_line(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let after_prefix = trimmed.strip_prefix(DISCOVER_SCUTIL_NAMESERVER_PREFIX)?;
    let (_, after_index) = after_prefix.split_once(DISCOVER_SCUTIL_NAMESERVER_SUFFIX)?;
    let value = after_index
        .trim()
        .strip_prefix(DISCOVER_COLON_SEPARATOR)?
        .trim();
    parse_discovered_address_text(value)
}

fn collect_linux_dns_resolvers(output: &str, resolvers: &mut BTreeSet<String>) {
    let mut in_resolvectl_dns_list = false;
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            in_resolvectl_dns_list = false;
            continue;
        }
        if is_resolv_conf_nameserver_line(trimmed) {
            if let Some(resolver) = parse_resolv_conf_nameserver_line(trimmed) {
                resolvers.insert(resolver);
            }
            in_resolvectl_dns_list = false;
            continue;
        }
        if let Some(value) = parse_resolvectl_dns_value(trimmed) {
            add_dns_values(value, resolvers);
            in_resolvectl_dns_list = true;
            continue;
        }
        if in_resolvectl_dns_list && add_resolvectl_continuation_values(trimmed, resolvers) {
            continue;
        }
        in_resolvectl_dns_list = false;
    }
}

fn is_resolv_conf_nameserver_line(line: &str) -> bool {
    line.split_whitespace().next() == Some(DISCOVER_RESOLV_CONF_NAMESERVER_KEYWORD)
}

fn parse_resolv_conf_nameserver_line(line: &str) -> Option<String> {
    let without_comment = strip_resolv_conf_comment(line);
    let fields: Vec<&str> = without_comment.split_whitespace().collect();
    if fields.first().copied() != Some(DISCOVER_RESOLV_CONF_NAMESERVER_KEYWORD) {
        return None;
    }
    parse_discovered_address_text(fields.get(1)?)
}

fn parse_resolvectl_dns_value(line: &str) -> Option<&str> {
    line.strip_prefix(DISCOVER_RESOLVECTL_DNS_SERVERS_PREFIX)
        .or_else(|| line.strip_prefix(DISCOVER_RESOLVECTL_CURRENT_DNS_SERVER_PREFIX))
        .map(str::trim)
}

fn add_dns_values(text: &str, resolvers: &mut BTreeSet<String>) -> bool {
    let without_comment = strip_resolv_conf_comment(text);
    let mut added = false;
    for token in without_comment.split_whitespace() {
        if let Some(resolver) = parse_discovered_address_text(token) {
            resolvers.insert(resolver);
            added = true;
        }
    }
    added
}

fn add_resolvectl_continuation_values(text: &str, resolvers: &mut BTreeSet<String>) -> bool {
    let without_comment = strip_resolv_conf_comment(text);
    let mut parsed_values = Vec::new();
    for token in without_comment.split_whitespace() {
        let Some(resolver) = parse_discovered_address_text(token) else {
            return false;
        };
        parsed_values.push(resolver);
    }
    if parsed_values.is_empty() {
        return false;
    }
    resolvers.extend(parsed_values);
    true
}

fn strip_resolv_conf_comment(line: &str) -> &str {
    let mut end = line.len();
    for marker in DISCOVER_RESOLV_CONF_COMMENT_MARKERS {
        if let Some(index) = line.find(marker) {
            end = end.min(index);
        }
    }
    &line[..end]
}

fn parse_discovered_address_text(raw: &str) -> Option<String> {
    parse_discovered_address(raw).map(|address| address.address)
}

fn parse_usable_ip(raw: &str) -> Option<IpAddr> {
    let ip_address = parse_discover_ip(raw)?;
    let is_usable = !ip_address.is_unspecified()
        && !ip_address.is_multicast()
        && ip_address != IpAddr::V4(Ipv4Addr::BROADCAST);
    is_usable.then_some(ip_address)
}

fn parse_discover_ip(raw: &str) -> Option<IpAddr> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    parse_ip_literal(strip_ipv6_zone(trimmed))
}

fn strip_ipv6_zone(raw: &str) -> &str {
    match raw.split_once(DISCOVER_IPV6_ZONE_SEPARATOR) {
        Some((address, _zone)) if address.contains(DISCOVER_COLON_SEPARATOR) => address,
        _ => raw,
    }
}

fn parse_macos_neighbour_line(line: &str) -> Option<Neighbour> {
    parse_arp_an_line(line).or_else(|| parse_ndp_line(line))
}

fn parse_linux_neighbour_line(line: &str) -> Option<Neighbour> {
    parse_ip_neigh_line(line).or_else(|| parse_arp_an_line(line))
}

fn parse_arp_an_line(line: &str) -> Option<Neighbour> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.contains(&DISCOVER_PERMANENT_KEYWORD) {
        return None;
    }
    let address_field = fields.iter().skip(1).find(|field| {
        field.starts_with(DISCOVER_ARP_ADDRESS_PREFIX)
            && field.ends_with(DISCOVER_ARP_ADDRESS_SUFFIX)
    })?;
    let address_token = address_field
        .strip_prefix(DISCOVER_ARP_ADDRESS_PREFIX)?
        .strip_suffix(DISCOVER_ARP_ADDRESS_SUFFIX)?;
    let address = parse_discovered_address(address_token)?;
    let mac_field = find_keyword_value(&fields, DISCOVER_AT_KEYWORD)?;
    let interface = find_keyword_value(&fields, DISCOVER_ON_KEYWORD)?;
    if is_skipped_interface(interface) {
        return None;
    }
    let mac_address = match parse_neighbour_mac_address(mac_field) {
        NeighbourMacAddress::Group => return None,
        NeighbourMacAddress::Usable(value) => Some(value),
        NeighbourMacAddress::Unusable => None,
    };
    Some(Neighbour {
        address: address.address,
        mac_address,
        interface: interface.to_owned(),
        family: address.family,
    })
}

fn parse_ndp_line(line: &str) -> Option<Neighbour> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 3 || fields.get(3).copied() == Some(DISCOVER_PERMANENT_KEYWORD) {
        return None;
    }
    let address = parse_discovered_address(fields[0])?;
    let interface = fields[2];
    if is_skipped_interface(interface) {
        return None;
    }
    let mac_address = match parse_neighbour_mac_address(fields[1]) {
        NeighbourMacAddress::Group => return None,
        NeighbourMacAddress::Usable(value) => Some(value),
        NeighbourMacAddress::Unusable => None,
    };
    Some(Neighbour {
        address: address.address,
        mac_address,
        interface: interface.to_owned(),
        family: address.family,
    })
}

fn parse_ip_neigh_line(line: &str) -> Option<Neighbour> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let address = parse_discovered_address(fields.first()?)?;
    let interface = find_keyword_value(&fields, DISCOVER_DEV_KEYWORD)?;
    if is_skipped_interface(interface) {
        return None;
    }
    let mac_address = match find_keyword_value(&fields, DISCOVER_LLADDR_KEYWORD)
        .map(parse_neighbour_mac_address)
    {
        Some(NeighbourMacAddress::Group) => return None,
        Some(NeighbourMacAddress::Usable(value)) => Some(value),
        Some(NeighbourMacAddress::Unusable) | None => None,
    };
    Some(Neighbour {
        address: address.address,
        mac_address,
        interface: interface.to_owned(),
        family: address.family,
    })
}

/// Classification of a neighbour row's link-layer address.
enum NeighbourMacAddress {
    /// Broadcast or multicast link-layer pseudo entry to drop.
    Group,
    /// Normalized unicast MAC address to report.
    Usable(String),
    /// Incomplete, nil or malformed MAC address reported as absent.
    Unusable,
}

fn parse_neighbour_mac_address(raw: &str) -> NeighbourMacAddress {
    let padded = pad_mac_address_octets(raw);
    if is_broadcast_or_multicast_mac_address(&padded) {
        return NeighbourMacAddress::Group;
    }
    match normalize_mac_address(&padded) {
        Some(value) => NeighbourMacAddress::Usable(value),
        None => NeighbourMacAddress::Unusable,
    }
}

fn pad_mac_address_octets(raw: &str) -> String {
    let parts: Vec<&str> = raw.split(DISCOVER_COLON_SEPARATOR).collect();
    if parts.len() != DISCOVER_MAC_OCTET_COUNT {
        return raw.to_owned();
    }
    let mut padded = String::with_capacity(raw.len());
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            padded.push(DISCOVER_COLON_SEPARATOR);
        }
        if part.len() == 1 && part.chars().all(|character| character.is_ascii_hexdigit()) {
            padded.push(DISCOVER_MAC_OCTET_PADDING_DIGIT);
        }
        padded.push_str(part);
    }
    padded
}

fn is_skipped_interface(interface: &str) -> bool {
    interface.starts_with(DISCOVER_LOOPBACK_INTERFACE_PREFIX)
        || interface.starts_with(DISCOVER_AWDL_INTERFACE_PREFIX)
        || interface.starts_with(DISCOVER_LLW_INTERFACE_PREFIX)
}

fn sort_and_deduplicate_gateways(gateways: &mut Vec<DefaultGateway>) {
    gateways.sort_by(|left, right| {
        (left.family, &left.gateway, &left.interface).cmp(&(
            right.family,
            &right.gateway,
            &right.interface,
        ))
    });
    gateways.dedup();
}

fn sort_and_deduplicate_neighbours(neighbours: &mut Vec<Neighbour>) {
    neighbours.sort_by(|left, right| {
        (
            left.family,
            &left.address,
            &left.interface,
            &left.mac_address,
        )
            .cmp(&(
                right.family,
                &right.address,
                &right.interface,
                &right.mac_address,
            ))
    });
    neighbours.dedup();
}

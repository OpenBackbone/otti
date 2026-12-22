//! Read-only host network discovery for `otti discover`.

use std::collections::BTreeSet;
use std::io::Write;
use std::net::IpAddr;

use otti_api::normalize_mac_address;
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
    DISCOVER_RESOLV_CONF_COMMENT_MARKERS, DISCOVER_RESOLV_CONF_NAMESERVER_KEYWORD,
    DISCOVER_RESOLVECTL_CURRENT_DNS_SERVER_PREFIX, DISCOVER_RESOLVECTL_DNS_SERVERS_PREFIX,
    DISCOVER_SCUTIL_NAMESERVER_PREFIX, DISCOVER_SCUTIL_NAMESERVER_SUFFIX,
    DISCOVER_SHOW_ALL_ARGUMENT, DISCOVER_SOURCE_DEFAULT_GATEWAYS, DISCOVER_SOURCE_DNS_RESOLVERS,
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
            vec![build_discover_command(
                NETSTAT_COMMAND,
                &[NETSTAT_ROUTE_ARGUMENT],
            )],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_DNS_RESOLVERS,
            DiscoverSourceKind::DnsResolvers,
            vec![build_discover_command(
                SCUTIL_COMMAND,
                &[SCUTIL_DNS_ARGUMENT],
            )],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV4_NEIGHBOURS,
            DiscoverSourceKind::Neighbours,
            vec![build_discover_command(
                ARP_COMMAND,
                &[DISCOVER_SHOW_ALL_ARGUMENT],
            )],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV6_NEIGHBOURS,
            DiscoverSourceKind::Neighbours,
            vec![build_discover_command(
                NDP_COMMAND,
                &[DISCOVER_SHOW_ALL_ARGUMENT],
            )],
        ),
    ]
}

fn build_linux_discover_sources() -> Vec<DiscoverSource> {
    vec![
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV4_DEFAULT_GATEWAYS,
            DiscoverSourceKind::DefaultGateways,
            vec![
                build_discover_command(IP_COMMAND, &IP_ROUTE_DEFAULT_ARGUMENTS),
                build_discover_command(ROUTE_COMMAND, &[ROUTE_NUMERIC_ARGUMENT]),
            ],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV6_DEFAULT_GATEWAYS,
            DiscoverSourceKind::DefaultGateways,
            vec![build_discover_command(
                IP_COMMAND,
                &IP6_ROUTE_DEFAULT_ARGUMENTS,
            )],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_DNS_RESOLVERS,
            DiscoverSourceKind::DnsResolvers,
            vec![
                build_discover_command(RESOLVECTL_COMMAND, &[RESOLVECTL_STATUS_ARGUMENT]),
                build_discover_command(CAT_COMMAND, &[RESOLV_CONF_PATH]),
            ],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV4_NEIGHBOURS,
            DiscoverSourceKind::Neighbours,
            vec![
                build_discover_command(IP_COMMAND, &IP4_NEIGH_ARGUMENTS),
                build_discover_command(ARP_COMMAND, &[DISCOVER_SHOW_ALL_ARGUMENT]),
            ],
        ),
        DiscoverSource::new(
            DISCOVER_SOURCE_IPV6_NEIGHBOURS,
            DiscoverSourceKind::Neighbours,
            vec![build_discover_command(IP_COMMAND, &IP6_NEIGH_ARGUMENTS)],
        ),
    ]
}

fn build_discover_command(program: &str, arguments: &[&str]) -> ProbeCommand {
    ProbeCommand {
        program: program.to_owned(),
        arguments: arguments
            .iter()
            .map(|argument| (*argument).to_owned())
            .collect(),
    }
}

fn discover_sources(platform: DiscoverPlatform, runner: &dyn CommandRunner) -> DiscoverOutcome {
    let mut gateways = Vec::new();
    let mut dns_resolvers = Vec::new();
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
    let dns_resolvers = dns_resolvers.into_iter().collect::<BTreeSet<_>>();
    let dns_resolvers = dns_resolvers.into_iter().collect();
    sort_and_deduplicate_neighbours(&mut neighbours);
    DiscoverOutcome {
        report: DiscoverReport {
            platform,
            default_gateways: gateways,
            dns_resolvers,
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
    let gateway = parse_discover_gateway(fields[1])?;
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
    let gateway = parse_discover_gateway(gateway_token)?;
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
    let gateway = parse_discover_gateway(fields[1])?;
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

struct DiscoveredGateway {
    address: String,
    family: AddressFamily,
}

fn parse_discover_gateway(raw: &str) -> Option<DiscoveredGateway> {
    let ip_address = parse_usable_ip(raw)?;
    Some(DiscoveredGateway {
        address: ip_address.to_string(),
        family: get_address_family(ip_address),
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
    canonicalize_ip_literal(value)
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
        if in_resolvectl_dns_list && add_dns_values(trimmed, resolvers) {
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
    canonicalize_ip_literal(fields.get(1)?)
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
        if let Some(resolver) = canonicalize_ip_literal(token) {
            resolvers.insert(resolver);
            added = true;
        }
    }
    added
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

fn canonicalize_ip_literal(raw: &str) -> Option<String> {
    parse_ip_literal(raw).map(|ip_address| ip_address.to_string())
}

fn parse_usable_ip(raw: &str) -> Option<IpAddr> {
    let ip_address = parse_ip_literal(raw)?;
    (!ip_address.is_unspecified()).then_some(ip_address)
}

fn parse_ip_literal(raw: &str) -> Option<IpAddr> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    strip_ipv6_zone(trimmed).parse::<IpAddr>().ok()
}

fn strip_ipv6_zone(raw: &str) -> &str {
    match raw.split_once(DISCOVER_IPV6_ZONE_SEPARATOR) {
        Some((address, _zone)) if address.contains(DISCOVER_COLON_SEPARATOR) => address,
        _ => raw,
    }
}

fn get_address_family(ip_address: IpAddr) -> AddressFamily {
    match ip_address {
        IpAddr::V4(_) => AddressFamily::Ipv4,
        IpAddr::V6(_) => AddressFamily::Ipv6,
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
    let address_field = fields.iter().skip(1).find(|field| {
        field.starts_with(DISCOVER_ARP_ADDRESS_PREFIX)
            && field.ends_with(DISCOVER_ARP_ADDRESS_SUFFIX)
    })?;
    let address_token = address_field
        .strip_prefix(DISCOVER_ARP_ADDRESS_PREFIX)?
        .strip_suffix(DISCOVER_ARP_ADDRESS_SUFFIX)?;
    let address = parse_neighbour_address(address_token)?;
    let at_index = fields
        .iter()
        .position(|field| *field == DISCOVER_AT_KEYWORD)?;
    let mac_field = *fields.get(at_index + 1)?;
    let on_offset = fields
        .iter()
        .skip(at_index + 2)
        .position(|field| *field == DISCOVER_ON_KEYWORD)?;
    let interface = *fields.get(at_index + 2 + on_offset + 1)?;
    if is_skipped_interface(interface) {
        return None;
    }
    Some(Neighbour {
        address: address.address,
        mac_address: parse_optional_mac(mac_field),
        interface: interface.to_owned(),
        family: address.family,
    })
}

fn parse_ndp_line(line: &str) -> Option<Neighbour> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 3 || fields[1] == DISCOVER_DEV_KEYWORD {
        return None;
    }
    let address = parse_neighbour_address(fields[0])?;
    let interface = fields[2];
    if is_skipped_interface(interface) {
        return None;
    }
    Some(Neighbour {
        address: address.address,
        mac_address: parse_optional_mac(fields[1]),
        interface: interface.to_owned(),
        family: address.family,
    })
}

fn parse_ip_neigh_line(line: &str) -> Option<Neighbour> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let address = parse_neighbour_address(fields.first()?)?;
    let dev_index = fields
        .iter()
        .position(|field| *field == DISCOVER_DEV_KEYWORD)?;
    let interface = *fields.get(dev_index + 1)?;
    if is_skipped_interface(interface) {
        return None;
    }
    let mac_address = fields
        .iter()
        .position(|field| *field == DISCOVER_LLADDR_KEYWORD)
        .and_then(|index| fields.get(index + 1))
        .and_then(|field| parse_optional_mac(field));
    Some(Neighbour {
        address: address.address,
        mac_address,
        interface: interface.to_owned(),
        family: address.family,
    })
}

struct DiscoveredNeighbourAddress {
    address: String,
    family: AddressFamily,
}

fn parse_neighbour_address(raw: &str) -> Option<DiscoveredNeighbourAddress> {
    let ip_address = parse_usable_ip(raw)?;
    Some(DiscoveredNeighbourAddress {
        address: ip_address.to_string(),
        family: get_address_family(ip_address),
    })
}

fn parse_optional_mac(raw: &str) -> Option<String> {
    normalize_mac_address(&pad_mac_address_octets(raw))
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

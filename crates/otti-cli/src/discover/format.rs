//! Human-readable and JSON formatting for discovery reports.

use crate::constant::{
    OUTPUT_DISCOVER_DEFAULT_GATEWAYS_LABEL, OUTPUT_DISCOVER_DNS_RESOLVERS_LABEL,
    OUTPUT_DISCOVER_FAMILY_IPV4, OUTPUT_DISCOVER_FAMILY_IPV6, OUTPUT_DISCOVER_NEIGHBOURS_LABEL,
    OUTPUT_DISCOVER_NONE_PLACEHOLDER, OUTPUT_DISCOVER_PLATFORM_LABEL,
    OUTPUT_DISCOVER_PLATFORM_LINUX, OUTPUT_DISCOVER_PLATFORM_MACOS, OUTPUT_DISCOVER_WARNINGS_LABEL,
    OUTPUT_FIELD_LABEL_SEPARATOR, OUTPUT_FIELD_SEPARATOR, OUTPUT_STEP_SEPARATOR,
};
use crate::error::CliError;
use crate::output::{format_pretty_json, join_output_lines};

use super::{AddressFamily, DefaultGateway, DiscoverPlatform, DiscoverReport, Neighbour};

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

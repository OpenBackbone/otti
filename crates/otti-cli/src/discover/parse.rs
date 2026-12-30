//! Platform-specific parsers for discovery command output.

use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr};

use otti_api::{is_broadcast_or_multicast_mac_address, normalize_mac_address};

use crate::constant::{
    DISCOVER_ARP_ADDRESS_PREFIX, DISCOVER_ARP_ADDRESS_SUFFIX, DISCOVER_AT_KEYWORD,
    DISCOVER_AWDL_INTERFACE_PREFIX, DISCOVER_COLON_SEPARATOR, DISCOVER_DEFAULT_ROUTE_KEYWORD,
    DISCOVER_DEV_KEYWORD, DISCOVER_IPV6_ZONE_SEPARATOR, DISCOVER_LEGACY_DEFAULT_DESTINATION,
    DISCOVER_LLADDR_KEYWORD, DISCOVER_LLW_INTERFACE_PREFIX, DISCOVER_LOOPBACK_INTERFACE_PREFIX,
    DISCOVER_MAC_OCTET_COUNT, DISCOVER_MAC_OCTET_PADDING_DIGIT, DISCOVER_NETSTAT_INTERNET_SECTION,
    DISCOVER_NETSTAT_INTERNET6_SECTION, DISCOVER_ON_KEYWORD, DISCOVER_PERMANENT_KEYWORD,
    DISCOVER_RESOLV_CONF_COMMENT_MARKERS, DISCOVER_RESOLV_CONF_NAMESERVER_KEYWORD,
    DISCOVER_RESOLVECTL_CURRENT_DNS_SERVER_PREFIX, DISCOVER_RESOLVECTL_DNS_SERVERS_PREFIX,
    DISCOVER_SCUTIL_NAMESERVER_PREFIX, DISCOVER_SCUTIL_NAMESERVER_SUFFIX, DISCOVER_VIA_KEYWORD,
};
use crate::ip::parse_ip_literal;

use super::{AddressFamily, DefaultGateway, DiscoverPlatform, Neighbour};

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
    build_default_gateway(fields[1], fields[3])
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
    build_default_gateway(gateway_token, interface)
}

fn parse_linux_legacy_route_default_line(line: &str) -> Option<DefaultGateway> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 3 || fields[0] != DISCOVER_LEGACY_DEFAULT_DESTINATION {
        return None;
    }
    let interface = fields[fields.len() - 1];
    build_default_gateway(fields[1], interface)
}

fn build_default_gateway(gateway_token: &str, interface: &str) -> Option<DefaultGateway> {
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
    build_neighbour(address, interface, Some(mac_field))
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
    build_neighbour(address, interface, Some(fields[1]))
}

fn parse_ip_neigh_line(line: &str) -> Option<Neighbour> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let address = parse_discovered_address(fields.first()?)?;
    let interface = find_keyword_value(&fields, DISCOVER_DEV_KEYWORD)?;
    if is_skipped_interface(interface) {
        return None;
    }
    let mac_field = find_keyword_value(&fields, DISCOVER_LLADDR_KEYWORD);
    build_neighbour(address, interface, mac_field)
}

fn build_neighbour(
    address: DiscoveredAddress,
    interface: &str,
    mac_field: Option<&str>,
) -> Option<Neighbour> {
    let mac_address = match mac_field.map(parse_neighbour_mac_address) {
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

pub(super) fn sort_and_deduplicate_gateways(gateways: &mut Vec<DefaultGateway>) {
    gateways.sort_by(|left, right| {
        (left.family, &left.gateway, &left.interface).cmp(&(
            right.family,
            &right.gateway,
            &right.interface,
        ))
    });
    gateways.dedup();
}

pub(super) fn sort_and_deduplicate_neighbours(neighbours: &mut Vec<Neighbour>) {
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

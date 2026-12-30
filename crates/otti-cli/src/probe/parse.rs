//! Parsers for probe command output and ADB mDNS listings.

use std::collections::{BTreeMap, BTreeSet};

use otti_api::{normalize_mac_address, normalize_smbios_uuid};
use otti_shared::identity::parse_machine_id as parse_shared_machine_id;
use uuid::Uuid;

use crate::constant::{
    ADB_CONNECT_ALREADY_CONNECTED_PREFIX, ADB_CONNECT_CONNECTED_PREFIX,
    ADB_MDNS_CLASSIC_SERVICE_TYPE, ADB_MDNS_SERVICE_TRAILING_DOT, ADB_MDNS_SERVICE_TYPE,
    ADB_MDNS_SERVICES_FIELD_COUNT, ADB_MDNS_SERVICES_FIELD_SEPARATOR, ADB_PROPERTY_BRACKET_CLOSE,
    ADB_PROPERTY_BRACKET_OPEN, ADB_PROPERTY_KEY_VALUE_SEPARATOR, ADB_PROPERTY_MODEL,
    ADB_PROPERTY_SERIAL, PROBE_OUTPUT_FIELD_SEPARATOR, SERIAL_PLACEHOLDER_VALUES,
    SSH_OUTPUT_MAC_KEY, SSH_OUTPUT_MACHINE_ID_KEY, SSH_OUTPUT_OTTI_AGENT_KEY,
    SSH_OUTPUT_OTTI_AGENT_PRESENT_VALUE, SSH_OUTPUT_PRODUCT_SERIAL_KEY,
    SSH_OUTPUT_PRODUCT_UUID_KEY,
};

use super::command::is_valid_explicit_adb_target;
use super::{ProbeError, ProbeObservation};

/// Resolves an ADB mDNS instance to its `host:port` from `adb mdns services`
/// output, preferring the wireless-debugging service type and falling back
/// to the classic-mode one.
pub fn resolve_adb_mdns_target(mdns_services_output: &str, instance: &str) -> Option<String> {
    resolve_adb_mdns_target_of_type(mdns_services_output, instance, ADB_MDNS_SERVICE_TYPE).or_else(
        || {
            resolve_adb_mdns_target_of_type(
                mdns_services_output,
                instance,
                ADB_MDNS_CLASSIC_SERVICE_TYPE,
            )
        },
    )
}

/// Resolves an ADB mDNS instance to its `host:port` among entries of one
/// service type.
fn resolve_adb_mdns_target_of_type(
    mdns_services_output: &str,
    instance: &str,
    service_type_filter: &str,
) -> Option<String> {
    for line in mdns_services_output.lines() {
        let fields: Vec<&str> = line.split(ADB_MDNS_SERVICES_FIELD_SEPARATOR).collect();
        if fields.len() != ADB_MDNS_SERVICES_FIELD_COUNT {
            continue;
        }
        let service_instance = fields[0];
        let service_type = fields[1].trim_end_matches(ADB_MDNS_SERVICE_TRAILING_DOT);
        let target = fields[2];
        if service_instance != instance || service_type != service_type_filter {
            continue;
        }
        if !is_valid_explicit_adb_target(target) {
            continue;
        }
        return Some(target.to_owned());
    }
    None
}

/// Reads `adb connect` output, which reports connection failure in its text
/// while still exiting successfully.
pub fn parse_adb_connect_output(output: &str, target: &str) -> Result<(), ProbeError> {
    let trimmed_output = output.trim();
    if trimmed_output.starts_with(ADB_CONNECT_CONNECTED_PREFIX)
        || trimmed_output.starts_with(ADB_CONNECT_ALREADY_CONNECTED_PREFIX)
    {
        return Ok(());
    }
    Err(ProbeError::AdbConnectFailed {
        target: target.to_owned(),
        detail: trimmed_output.to_owned(),
    })
}

/// Parses a machine ID value, rejecting empty and uninitialized text.
pub fn parse_machine_id(raw: &str) -> Option<String> {
    parse_shared_machine_id(raw).map(str::to_owned)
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
    for trimmed in output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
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

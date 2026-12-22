//! Inventory YAML of agentless proxy devices.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use otti_api::constant::{LABEL_PREFIX, NODE_KIND_DEVICE};
use otti_api::normalize_mac_address;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::constant::{
    DEFAULT_INVENTORY_TTL_SECONDS, INVENTORY_FORMAT, PATH_BACKSLASH_SEPARATOR,
    PATH_CURRENT_DIRECTORY, PATH_PARENT_DIRECTORY, URL_PATH_SEPARATOR,
};
use crate::probe::{
    validate_adb_target, validate_ping_address, validate_ssh_destination, validate_tcp_target,
};

/// Kind of transport used to probe an inventory device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum TransportConfig {
    /// Fixed probe over the system SSH client.
    Ssh {
        /// Single SSH destination argument, e.g. `user@host`.
        destination: String,
    },
    /// Fixed probe over the system ADB client.
    Adb {
        /// ADB target, either `mdns:<instance>` or an explicit `host:port`.
        target: String,
    },
    /// Fixed reachability probe over ICMP echo to an IP literal.
    Ping {
        /// IP literal to ping.
        address: String,
    },
    /// Fixed reachability probe over TCP to an IP literal and port.
    Tcp {
        /// IP literal to connect to.
        address: String,
        /// TCP port to connect to.
        #[schemars(range(min = 1))]
        port: u16,
    },
}

/// Inventory YAML exactly as written, before defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InventoryFile {
    /// Inventory format; must be 1.
    pub format: u32,
    /// Devices the proxy probes and reports.
    pub devices: Vec<InventoryDeviceFile>,
}

/// One inventory device exactly as written, before defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InventoryDeviceFile {
    /// Public ID and stable device name in the inventory.
    pub name: String,
    /// Optional MAC address used only as an identity hint, normalized with
    /// `otti_api::normalize_mac_address`.
    pub mac_address: Option<String>,
    /// Kind of the subject node; defaults to `device`.
    pub kind: Option<String>,
    /// `io.otti.*` labels of the subject node.
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
    /// Declared metadata key/value pairs of the subject node.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
    /// Liveness TTL of the proxy report, in seconds; defaults to 86400.
    #[schemars(range(min = 1))]
    pub ttl_seconds: Option<u32>,
    /// Transport used to probe the device.
    pub transport: TransportConfig,
}

/// Inventory after defaults and validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventory {
    /// Inventory format; always [`INVENTORY_FORMAT`].
    pub format: u32,
    /// Validated inventory devices in file order.
    pub devices: Vec<InventoryDevice>,
}

/// One validated inventory device with its resolved defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryDevice {
    /// Public ID and stable device name in the inventory.
    pub name: String,
    /// Kind of the subject node.
    pub kind: String,
    /// Normalized MAC address used only as an identity hint.
    pub mac_address: Option<String>,
    /// `io.otti.*` labels of the subject node.
    pub labels: BTreeMap<String, String>,
    /// Declared metadata key/value pairs of the subject node.
    pub metadata: BTreeMap<String, String>,
    /// Liveness TTL of the proxy report, in seconds.
    pub ttl_seconds: u32,
    /// Transport used to probe the device.
    pub transport: TransportConfig,
}

/// Errors reading, parsing or validating an inventory.
#[derive(Debug, thiserror::Error)]
pub enum InventoryError {
    /// Reading the inventory file failed.
    #[error("cannot read inventory file {path}: {source}")]
    Read {
        /// Path of the unreadable inventory file.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The YAML text did not match the inventory schema.
    #[error("invalid inventory: {0}")]
    Parse(#[from] otti_api::YamlError),
    /// The inventory declared a format this binary does not support.
    #[error("unsupported inventory format {got} (expected {expected})")]
    UnsupportedFormat {
        /// Format value found in the inventory.
        got: u32,
        /// The only format this binary accepts.
        expected: u32,
    },
    /// An inventory device name is empty or whitespace-only.
    #[error("inventory device name must not be empty")]
    EmptyName,
    /// An inventory device name is unsafe as a public ID or state file name.
    #[error("inventory device name {name:?} is invalid")]
    InvalidDeviceName {
        /// The rejected device name.
        name: String,
    },
    /// Two inventory devices have the same name.
    #[error("duplicate inventory device name {name:?}")]
    DuplicateName {
        /// The repeated device name.
        name: String,
    },
    /// A label key does not start with the Otti label prefix.
    #[error("inventory label key {key:?} must start with {prefix:?}")]
    InvalidLabelKey {
        /// The invalid label key.
        key: String,
        /// The required label prefix.
        prefix: &'static str,
    },
    /// A metadata key is empty or whitespace-only.
    #[error("inventory metadata key {key:?} must not be empty")]
    InvalidMetadataKey {
        /// The invalid metadata key.
        key: String,
    },
    /// An inventory device TTL is not positive.
    #[error("inventory device {name:?} ttl_seconds must be at least 1")]
    InvalidTtl {
        /// The device with the invalid TTL.
        name: String,
    },
    /// A transport destination or target is empty or not valid for its probe.
    #[error("inventory device {name:?} has an invalid transport: {reason}")]
    InvalidTransport {
        /// The device with the invalid transport.
        name: String,
        /// Why the transport is invalid.
        reason: String,
    },
    /// An inventory device MAC address is not a valid MAC address.
    #[error("inventory device {name:?} has an invalid MAC address {value:?}")]
    InvalidMacAddress {
        /// The device with the invalid MAC address.
        name: String,
        /// The rejected MAC address text.
        value: String,
    },
}

/// Parses and validates inventory YAML, resolving absent fields from the
/// defaults.
pub fn parse_inventory(yaml: &str) -> Result<Inventory, InventoryError> {
    let file: InventoryFile = otti_api::parse_yaml(yaml)?;
    if file.format != INVENTORY_FORMAT {
        return Err(InventoryError::UnsupportedFormat {
            got: file.format,
            expected: INVENTORY_FORMAT,
        });
    }
    let mut seen_names = BTreeSet::new();
    let mut devices = Vec::with_capacity(file.devices.len());
    for file_device in file.devices {
        devices.push(build_inventory_device(file_device, &mut seen_names)?);
    }
    Ok(Inventory {
        format: file.format,
        devices,
    })
}

/// Loads and validates the inventory file at `path`.
pub fn load_inventory(path: &Path) -> Result<Inventory, InventoryError> {
    let yaml = std::fs::read_to_string(path).map_err(|source| InventoryError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    parse_inventory(&yaml)
}

/// Builds the JSON Schema of the inventory YAML file.
pub fn build_inventory_schema() -> schemars::Schema {
    schemars::schema_for!(InventoryFile)
}

/// Returns whether a device name is safe as a public ID and proxy state file
/// name.
pub fn is_valid_device_name(device_name: &str) -> bool {
    let contains_separator =
        device_name.contains(URL_PATH_SEPARATOR) || device_name.contains(PATH_BACKSLASH_SEPARATOR);
    !device_name.is_empty()
        && device_name.trim() == device_name
        && device_name != PATH_CURRENT_DIRECTORY
        && device_name != PATH_PARENT_DIRECTORY
        && !contains_separator
        && !device_name.chars().any(char::is_control)
}

/// Returns the inventory device named `name`, or `None` when absent.
pub fn get_inventory_device<'a>(
    inventory: &'a Inventory,
    name: &str,
) -> Option<&'a InventoryDevice> {
    inventory.devices.iter().find(|device| device.name == name)
}

fn build_inventory_device(
    file_device: InventoryDeviceFile,
    seen_names: &mut BTreeSet<String>,
) -> Result<InventoryDevice, InventoryError> {
    if file_device.name.trim().is_empty() {
        return Err(InventoryError::EmptyName);
    }
    if !is_valid_device_name(&file_device.name) {
        return Err(InventoryError::InvalidDeviceName {
            name: file_device.name,
        });
    }
    if !seen_names.insert(file_device.name.clone()) {
        return Err(InventoryError::DuplicateName {
            name: file_device.name,
        });
    }
    validate_label_keys(&file_device.labels)?;
    validate_metadata_keys(&file_device.metadata)?;
    let ttl_seconds = resolve_ttl_seconds(&file_device.name, file_device.ttl_seconds)?;
    validate_transport(&file_device.name, &file_device.transport)?;
    let mac_address = resolve_mac_address(&file_device.name, file_device.mac_address)?;
    Ok(InventoryDevice {
        name: file_device.name,
        kind: file_device
            .kind
            .unwrap_or_else(|| NODE_KIND_DEVICE.to_owned()),
        mac_address,
        labels: file_device.labels,
        metadata: file_device.metadata,
        ttl_seconds,
        transport: file_device.transport,
    })
}

fn validate_metadata_keys(metadata: &BTreeMap<String, String>) -> Result<(), InventoryError> {
    match otti_api::find_invalid_metadata_key(metadata.keys().map(String::as_str)) {
        Some(key) => Err(InventoryError::InvalidMetadataKey {
            key: key.to_owned(),
        }),
        None => Ok(()),
    }
}

fn validate_label_keys(labels: &BTreeMap<String, String>) -> Result<(), InventoryError> {
    for key in labels.keys() {
        if !key.starts_with(LABEL_PREFIX) {
            return Err(InventoryError::InvalidLabelKey {
                key: key.clone(),
                prefix: LABEL_PREFIX,
            });
        }
    }
    Ok(())
}

fn resolve_ttl_seconds(device_name: &str, configured: Option<u32>) -> Result<u32, InventoryError> {
    let ttl_seconds = configured.unwrap_or(DEFAULT_INVENTORY_TTL_SECONDS);
    if ttl_seconds == 0 {
        return Err(InventoryError::InvalidTtl {
            name: device_name.to_owned(),
        });
    }
    Ok(ttl_seconds)
}

fn resolve_mac_address(
    device_name: &str,
    configured: Option<String>,
) -> Result<Option<String>, InventoryError> {
    let Some(value) = configured else {
        return Ok(None);
    };
    normalize_mac_address(&value)
        .map(Some)
        .ok_or_else(|| InventoryError::InvalidMacAddress {
            name: device_name.to_owned(),
            value,
        })
}

fn validate_transport(
    device_name: &str,
    transport: &TransportConfig,
) -> Result<(), InventoryError> {
    let validation_result = match transport {
        TransportConfig::Ssh { destination } => validate_ssh_destination(destination),
        TransportConfig::Adb { target } => validate_adb_target(target),
        TransportConfig::Ping { address } => validate_ping_address(address),
        TransportConfig::Tcp { address, port } => validate_tcp_target(address, *port),
    };
    validation_result.map_err(|error| InventoryError::InvalidTransport {
        name: device_name.to_owned(),
        reason: error.to_string(),
    })
}

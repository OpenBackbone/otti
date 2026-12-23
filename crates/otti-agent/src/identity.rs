//! Agent reporter identity and node identity keys.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use otti_api::constant::{NODE_IDENTITY_HEX_LENGTH, UNINITIALIZED_MACHINE_ID};
use otti_api::{IdentityKey, derive_node_identity, normalize_mac_address, normalize_smbios_uuid};
use otti_shared::private_file::{
    PrivateDirectoryPolicy, ensure_private_directory, write_private_file,
};

use crate::constant::{
    IDENTITY_FILE_NAME, IFCONFIG_ETHER_KEYWORD, IFCONFIG_ETHERNET_INTERFACE_PREFIX,
    IFCONFIG_HEADER_FIELD_SEPARATOR, IFCONFIG_LOOPBACK_FLAG, IFCONFIG_LOOPBACK_PREFIX,
    IOREG_KEY_VALUE_SEPARATOR, IOREG_PLATFORM_UUID_KEY, IOREG_QUOTE, LINUX_LOOPBACK_INTERFACE_NAME,
    LINUX_SYSFS_ADDRESS_FILE_NAME, LINUX_SYSFS_DEVICE_ENTRY_NAME, LOWERCASE_HEX_FIRST_BYTE,
    LOWERCASE_HEX_LAST_BYTE, TEXT_INDENT_SPACE, TEXT_INDENT_TAB, WEAK_IDENTITY_BYTES,
};

/// Reporter identity and identity keys observed on the agent's host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentIdentity {
    /// Reporter ID derived from the machine ID, or a random persisted ID.
    pub reporter_id: String,
    /// Whether `reporter_id` is a random persisted ID instead of a machine ID
    /// hash.
    pub identity_weak: bool,
    /// Normalized subject identity keys, deduplicated and sorted.
    pub identity_keys: Vec<IdentityKey>,
}

/// Errors resolving the agent identity.
#[derive(Debug, thiserror::Error)]
pub enum IdentityError {
    /// A file or directory operation failed.
    #[error("I/O error at {path}: {source}")]
    Io {
        /// The path whose operation failed.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The operating system random source failed.
    #[error("random source failed: {0}")]
    Random(#[from] getrandom::Error),
    /// The persisted identity file has unusable contents.
    #[error("persisted identity file {path} is invalid")]
    InvalidPersistedIdentity {
        /// Path of the invalid identity file.
        path: PathBuf,
    },
}

/// Parses a machine ID file's contents, trimming whitespace and rejecting
/// empty or uninitialized values.
pub fn parse_machine_id(contents: &str) -> Option<Vec<u8>> {
    let trimmed = contents.trim();
    if trimmed.is_empty() || trimmed.as_bytes() == UNINITIALIZED_MACHINE_ID {
        return None;
    }
    Some(trimmed.as_bytes().to_vec())
}

/// Extracts the `IOPlatformUUID` value from `ioreg` output.
pub fn parse_ioreg_platform_uuid(output: &str) -> Option<String> {
    for line in output.lines() {
        let Some((key, value)) = line.split_once(IOREG_KEY_VALUE_SEPARATOR) else {
            continue;
        };
        if key.trim().trim_matches(IOREG_QUOTE) != IOREG_PLATFORM_UUID_KEY {
            continue;
        }
        let value = value.trim().trim_matches(IOREG_QUOTE);
        if value.is_empty() {
            return None;
        }
        return Some(value.to_owned());
    }
    None
}

/// Converts a raw SMBIOS UUID value into a normalized identity key.
pub fn parse_smbios_identity_key(raw: &str) -> Option<IdentityKey> {
    normalize_smbios_uuid(raw).map(IdentityKey::SmbiosUuid)
}

/// Extracts normalized, deduplicated, sorted non-loopback MAC addresses from
/// Ethernet interfaces in `ifconfig -a` output.
pub fn parse_ifconfig_mac_addresses(output: &str) -> Vec<String> {
    let mut addresses = BTreeSet::new();
    let mut is_loopback = false;
    let mut is_ethernet_interface = false;
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let is_header = !line.starts_with(TEXT_INDENT_SPACE) && !line.starts_with(TEXT_INDENT_TAB);
        if is_header {
            is_loopback = is_ifconfig_loopback_header(trimmed);
            is_ethernet_interface =
                is_macos_ethernet_interface(get_ifconfig_interface_name(trimmed));
            continue;
        }
        if is_loopback || !is_ethernet_interface {
            continue;
        }
        let Some(rest) = trimmed.strip_prefix(IFCONFIG_ETHER_KEYWORD) else {
            continue;
        };
        let Some(raw_mac) = rest.split_whitespace().next() else {
            continue;
        };
        if let Some(mac_address) = normalize_mac_address(raw_mac) {
            addresses.insert(mac_address);
        }
    }
    addresses.into_iter().collect()
}

/// Reads normalized, deduplicated, sorted non-loopback MAC addresses from
/// device-backed interfaces in a Linux sysfs network interface directory.
pub fn parse_linux_mac_addresses(
    sysfs_network_directory: &Path,
) -> Result<Vec<String>, IdentityError> {
    let entries = fs::read_dir(sysfs_network_directory).map_err(|source| IdentityError::Io {
        path: sysfs_network_directory.to_path_buf(),
        source,
    })?;
    let mut addresses = BTreeSet::new();
    for entry in entries {
        let entry = entry.map_err(|source| IdentityError::Io {
            path: sysfs_network_directory.to_path_buf(),
            source,
        })?;
        let file_name = entry.file_name();
        let Some(interface_name) = file_name.to_str() else {
            continue;
        };
        if interface_name == LINUX_LOOPBACK_INTERFACE_NAME {
            continue;
        }
        let interface_path = entry.path();
        match fs::metadata(&interface_path) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => continue,
            Err(source)
                if matches!(
                    source.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                continue;
            }
            Err(source) => {
                return Err(IdentityError::Io {
                    path: interface_path,
                    source,
                });
            }
        }
        let device_path = interface_path.join(LINUX_SYSFS_DEVICE_ENTRY_NAME);
        match fs::symlink_metadata(&device_path) {
            Ok(_) => {}
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => continue,
            Err(source) => {
                return Err(IdentityError::Io {
                    path: device_path,
                    source,
                });
            }
        }
        let address_path = interface_path.join(LINUX_SYSFS_ADDRESS_FILE_NAME);
        let contents = match fs::read_to_string(&address_path) {
            Ok(contents) => contents,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => continue,
            Err(source) => {
                return Err(IdentityError::Io {
                    path: address_path,
                    source,
                });
            }
        };
        if let Some(mac_address) = normalize_mac_address(contents.trim()) {
            addresses.insert(mac_address);
        }
    }
    Ok(addresses.into_iter().collect())
}

/// Builds sorted, deduplicated subject identity keys from a parsed SMBIOS key
/// and normalized MAC addresses.
pub fn build_identity_keys(
    smbios_identity: Option<IdentityKey>,
    mac_addresses: &[String],
) -> Vec<IdentityKey> {
    let mut keys = BTreeSet::new();
    if let Some(smbios_identity) = smbios_identity {
        keys.insert(smbios_identity);
    }
    for mac_address in mac_addresses {
        if let Some(normalized) = normalize_mac_address(mac_address) {
            keys.insert(IdentityKey::MacAddress(normalized));
        }
    }
    keys.into_iter().collect()
}

/// Reads `/etc/machine-id` on Linux.
#[cfg(target_os = "linux")]
pub fn read_linux_machine_id() -> Option<Vec<u8>> {
    fs::read_to_string(crate::constant::LINUX_MACHINE_ID_PATH)
        .ok()
        .and_then(|contents| parse_machine_id(&contents))
}

/// Reads the SMBIOS system UUID from `/sys/class/dmi/id/product_uuid` on Linux.
#[cfg(target_os = "linux")]
pub fn read_linux_smbios_uuid() -> Option<String> {
    fs::read_to_string(crate::constant::LINUX_SMBIOS_UUID_PATH).ok()
}

/// Reads non-loopback interface MAC addresses from sysfs on Linux.
#[cfg(target_os = "linux")]
pub fn read_linux_mac_addresses() -> Result<Vec<String>, IdentityError> {
    parse_linux_mac_addresses(Path::new(crate::constant::LINUX_SYSFS_NETWORK_DIRECTORY))
}

/// Reads `IOPlatformUUID` from `ioreg` on macOS.
#[cfg(target_os = "macos")]
pub fn read_macos_platform_uuid() -> Option<String> {
    let output = std::process::Command::new(crate::constant::IOREG_COMMAND)
        .args(crate::constant::IOREG_ARGUMENTS)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    parse_ioreg_platform_uuid(&stdout)
}

/// Reads non-loopback interface MAC addresses from `ifconfig` on macOS.
#[cfg(target_os = "macos")]
pub fn read_macos_mac_addresses() -> Result<Vec<String>, IdentityError> {
    let output = std::process::Command::new(crate::constant::IFCONFIG_COMMAND)
        .args(crate::constant::IFCONFIG_ARGUMENTS)
        .output()
        .map_err(|source| IdentityError::Io {
            path: PathBuf::from(crate::constant::IFCONFIG_COMMAND),
            source,
        })?;
    if !output.status.success() {
        return Ok(Vec::new());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(parse_ifconfig_mac_addresses(&stdout))
}

/// Loads or creates the random persisted 32-lowercase-hex weak reporter ID in
/// `state_dir`, stored with mode `0600`.
pub fn load_or_create_weak_identity(state_dir: &Path) -> Result<String, IdentityError> {
    let identity_path = state_dir.join(IDENTITY_FILE_NAME);
    match fs::read_to_string(&identity_path) {
        Ok(contents) => {
            let value = contents.trim();
            if is_valid_persisted_identity(value) {
                return Ok(value.to_owned());
            }
            return Err(IdentityError::InvalidPersistedIdentity {
                path: identity_path,
            });
        }
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {}
        Err(source) => {
            return Err(IdentityError::Io {
                path: identity_path,
                source,
            });
        }
    }
    ensure_private_directory(state_dir, PrivateDirectoryPolicy::Enforce).map_err(|source| {
        IdentityError::Io {
            path: state_dir.to_path_buf(),
            source,
        }
    })?;
    let mut bytes = [0_u8; WEAK_IDENTITY_BYTES];
    getrandom::fill(&mut bytes)?;
    let reporter_id = base16ct::lower::encode_string(&bytes);
    write_private_file(&identity_path, &reporter_id).map_err(|source| IdentityError::Io {
        path: identity_path,
        source,
    })?;
    Ok(reporter_id)
}

/// Resolves the reporter ID, weakness flag and subject identity keys from the
/// host's platform probes, falling back to a persisted random ID.
pub fn resolve_agent_identity(state_dir: &Path) -> Result<AgentIdentity, IdentityError> {
    let (reporter_id, identity_weak) = match probe_strong_reporter_id() {
        Some(reporter_id) => (reporter_id, false),
        None => (load_or_create_weak_identity(state_dir)?, true),
    };
    Ok(AgentIdentity {
        reporter_id,
        identity_weak,
        identity_keys: probe_identity_keys(),
    })
}

fn get_ifconfig_interface_name(header: &str) -> &str {
    header
        .split(IFCONFIG_HEADER_FIELD_SEPARATOR)
        .next()
        .unwrap_or_default()
}

fn is_ifconfig_loopback_header(header: &str) -> bool {
    get_ifconfig_interface_name(header).starts_with(IFCONFIG_LOOPBACK_PREFIX)
        || header.contains(IFCONFIG_LOOPBACK_FLAG)
}

fn is_macos_ethernet_interface(interface_name: &str) -> bool {
    let Some(suffix) = interface_name.strip_prefix(IFCONFIG_ETHERNET_INTERFACE_PREFIX) else {
        return false;
    };
    !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_valid_persisted_identity(value: &str) -> bool {
    value.len() == NODE_IDENTITY_HEX_LENGTH && value.bytes().all(is_lowercase_hex_byte)
}

fn is_lowercase_hex_byte(byte: u8) -> bool {
    byte.is_ascii_digit() || (LOWERCASE_HEX_FIRST_BYTE..=LOWERCASE_HEX_LAST_BYTE).contains(&byte)
}

#[cfg(target_os = "linux")]
fn probe_strong_reporter_id() -> Option<String> {
    let machine_id = read_linux_machine_id()?;
    derive_node_identity(&machine_id).ok()
}

#[cfg(target_os = "macos")]
fn probe_strong_reporter_id() -> Option<String> {
    let platform_uuid = read_macos_platform_uuid()?;
    derive_node_identity(platform_uuid.as_bytes()).ok()
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn probe_strong_reporter_id() -> Option<String> {
    None
}

#[cfg(target_os = "linux")]
fn probe_identity_keys() -> Vec<IdentityKey> {
    let smbios_identity = read_linux_smbios_uuid()
        .as_deref()
        .and_then(parse_smbios_identity_key);
    let mac_addresses = read_linux_mac_addresses().unwrap_or_default();
    build_identity_keys(smbios_identity, &mac_addresses)
}

#[cfg(target_os = "macos")]
fn probe_identity_keys() -> Vec<IdentityKey> {
    let platform_uuid = read_macos_platform_uuid();
    let smbios_identity = platform_uuid.as_deref().and_then(parse_smbios_identity_key);
    let mac_addresses = read_macos_mac_addresses().unwrap_or_default();
    build_identity_keys(smbios_identity, &mac_addresses)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn probe_identity_keys() -> Vec<IdentityKey> {
    Vec::new()
}

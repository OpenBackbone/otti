//! Inventory parsing, validation and schema drift.

mod common;

use common::constant::*;
use otti_api::YamlConfigError;
use otti_api::constant::{LABEL_PREFIX, NODE_KIND_DEVICE, NODE_KIND_MACHINE};
use otti_cli::constant::{DEFAULT_INVENTORY_TTL_SECONDS, INVENTORY_FORMAT};
use otti_cli::inventory::{
    InventoryError, TransportConfig, build_inventory_schema, load_inventory, parse_inventory,
};

#[test]
fn minimal_inventory_uses_defaults() {
    let inventory = parse_inventory(INVENTORY_MINIMAL_YAML).expect("valid inventory");
    assert_eq!(inventory.format, INVENTORY_FORMAT);
    assert_eq!(inventory.devices.len(), 1);
    let device = &inventory.devices[0];
    assert_eq!(device.name, TEST_NODE_PUBLIC_ID);
    assert_eq!(device.kind, NODE_KIND_DEVICE);
    assert!(device.labels.is_empty());
    assert_eq!(device.ttl_seconds, DEFAULT_INVENTORY_TTL_SECONDS);
    assert_eq!(
        device.transport,
        TransportConfig::Ssh {
            destination: TEST_SSH_DESTINATION.to_owned(),
        }
    );
}

#[test]
fn valid_inventory_resolves_devices() {
    let inventory = parse_inventory(INVENTORY_VALID_YAML).expect("valid inventory");
    assert_eq!(inventory.format, INVENTORY_FORMAT);
    assert_eq!(inventory.devices.len(), 2);
    let ssh_device = &inventory.devices[0];
    assert_eq!(ssh_device.name, TEST_NODE_PUBLIC_ID);
    assert_eq!(ssh_device.kind, NODE_KIND_MACHINE);
    assert_eq!(
        ssh_device
            .labels
            .get(TEST_INVENTORY_LABEL_KEY)
            .map(String::as_str),
        Some(TEST_INVENTORY_LABEL_VALUE)
    );
    assert_eq!(ssh_device.ttl_seconds, TEST_INVENTORY_TTL_SECONDS);
    assert_eq!(
        ssh_device.transport,
        TransportConfig::Ssh {
            destination: TEST_SSH_DESTINATION.to_owned(),
        }
    );
    let adb_device = &inventory.devices[1];
    assert_eq!(adb_device.name, TEST_ADB_DEVICE_NAME);
    assert_eq!(adb_device.kind, NODE_KIND_DEVICE);
    assert_eq!(adb_device.ttl_seconds, DEFAULT_INVENTORY_TTL_SECONDS);
    assert_eq!(
        adb_device.transport,
        TransportConfig::Adb {
            target: TEST_ADB_EXPLICIT_TARGET.to_owned(),
        }
    );
}

#[test]
fn example_inventory_parses() {
    let inventory = parse_inventory(EXAMPLE_INVENTORY_YAML).expect("example inventory");
    assert_eq!(inventory.format, INVENTORY_FORMAT);
    assert_eq!(inventory.devices.len(), 4);
    assert_eq!(inventory.devices[0].name, TEST_NODE_PUBLIC_ID);
    assert_eq!(inventory.devices[1].name, TEST_ADB_DEVICE_NAME);
    assert_eq!(inventory.devices[2].name, TEST_PING_DEVICE_NAME);
    assert_eq!(
        inventory.devices[2].mac_address.as_deref(),
        Some(TEST_PING_MAC_ADDRESS)
    );
    assert_eq!(
        inventory.devices[2].ttl_seconds,
        TEST_NETWORK_FABRIC_TTL_SECONDS
    );
    assert_eq!(
        inventory.devices[2].transport,
        TransportConfig::Ping {
            address: TEST_PING_IPV4_ADDRESS.to_owned(),
        }
    );
    assert_eq!(inventory.devices[3].name, TEST_TCP_DEVICE_NAME);
    assert_eq!(
        inventory.devices[3].mac_address.as_deref(),
        Some(TEST_TCP_MAC_ADDRESS)
    );
    assert_eq!(
        inventory.devices[3].transport,
        TransportConfig::Tcp {
            address: TEST_TCP_IPV6_ADDRESS.to_owned(),
            port: TEST_TCP_PORT,
        }
    );
}

#[test]
fn reachability_inventory_normalizes_mac_hints_and_resolves_transports() {
    let inventory = parse_inventory(INVENTORY_REACHABILITY_YAML).expect("reachability inventory");
    assert_eq!(inventory.devices.len(), 4);
    let ping_device = &inventory.devices[0];
    assert_eq!(ping_device.name, TEST_PING_DEVICE_NAME);
    assert_eq!(ping_device.kind, NODE_KIND_DEVICE);
    assert_eq!(
        ping_device.mac_address.as_deref(),
        Some(TEST_PING_MAC_ADDRESS)
    );
    assert_eq!(ping_device.ttl_seconds, TEST_NETWORK_FABRIC_TTL_SECONDS);
    assert_eq!(
        ping_device.transport,
        TransportConfig::Ping {
            address: TEST_PING_IPV4_ADDRESS.to_owned(),
        }
    );
    let tcp_device = &inventory.devices[1];
    assert_eq!(tcp_device.name, TEST_TCP_DEVICE_NAME);
    assert_eq!(
        tcp_device.mac_address.as_deref(),
        Some(TEST_TCP_MAC_ADDRESS)
    );
    assert_eq!(
        tcp_device.transport,
        TransportConfig::Tcp {
            address: TEST_TCP_IPV6_ADDRESS.to_owned(),
            port: TEST_TCP_PORT,
        }
    );
    let ping6_device = &inventory.devices[2];
    assert_eq!(ping6_device.name, TEST_PING6_DEVICE_NAME);
    assert_eq!(ping6_device.mac_address, None);
    assert_eq!(
        ping6_device.transport,
        TransportConfig::Ping {
            address: TEST_PING_IPV6_ADDRESS.to_owned(),
        }
    );
    let tcp4_device = &inventory.devices[3];
    assert_eq!(tcp4_device.name, TEST_TCP4_DEVICE_NAME);
    assert_eq!(tcp4_device.mac_address, None);
    assert_eq!(
        tcp4_device.transport,
        TransportConfig::Tcp {
            address: TEST_TCP_IPV4_ADDRESS.to_owned(),
            port: TEST_TCP4_PORT,
        }
    );
}

#[test]
fn invalid_mac_address_is_rejected() {
    let error = parse_inventory(INVENTORY_INVALID_MAC_YAML).expect_err("invalid MAC");
    assert!(matches!(
        error,
        InventoryError::InvalidMacAddress { name, value }
            if name == TEST_PING_DEVICE_NAME && value == TEST_INVALID_MAC_ADDRESS
    ));
}

#[test]
fn unusable_mac_address_is_rejected() {
    let error = parse_inventory(INVENTORY_UNUSABLE_MAC_YAML).expect_err("unusable MAC");
    assert!(matches!(
        error,
        InventoryError::InvalidMacAddress { name, value }
            if name == TEST_PING_DEVICE_NAME && value == TEST_UNUSABLE_MAC_ADDRESS
    ));
}

#[test]
fn invalid_ping_addresses_are_rejected() {
    let cases = [
        (INVENTORY_PING_HOSTNAME_YAML, TEST_PING_DEVICE_NAME),
        (INVENTORY_PING_EMPTY_ADDRESS_YAML, TEST_PING_DEVICE_NAME),
        (
            INVENTORY_PING_WHITESPACE_ADDRESS_YAML,
            TEST_PING_DEVICE_NAME,
        ),
    ];
    for (yaml, expected_name) in cases {
        let error = parse_inventory(yaml).expect_err(expected_name);
        assert!(matches!(
            error,
            InventoryError::InvalidTransport { name, .. } if name == expected_name
        ));
    }
}

#[test]
fn invalid_tcp_targets_are_rejected() {
    let cases = [
        (INVENTORY_TCP_ZERO_PORT_YAML, TEST_TCP_DEVICE_NAME),
        (INVENTORY_TCP_HOSTNAME_YAML, TEST_TCP_DEVICE_NAME),
    ];
    for (yaml, expected_name) in cases {
        let error = parse_inventory(yaml).expect_err(expected_name);
        assert!(matches!(
            error,
            InventoryError::InvalidTransport { name, .. } if name == expected_name
        ));
    }
}

#[test]
fn unknown_transport_field_is_rejected() {
    let error = parse_inventory(INVENTORY_UNKNOWN_TRANSPORT_FIELD_YAML)
        .expect_err("unknown transport field");
    assert!(matches!(error, InventoryError::Parse(_)));
}

#[test]
fn load_inventory_reads_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let path = temp_dir.path().join(TEST_INVENTORY_FILE_NAME);
    std::fs::write(&path, INVENTORY_MINIMAL_YAML).expect("write inventory");
    let inventory = load_inventory(&path).expect("load inventory");
    assert_eq!(inventory.devices.len(), 1);
}

#[test]
fn missing_inventory_file_is_read_error() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let path = temp_dir.path().join(TEST_INVENTORY_FILE_NAME);
    let error = load_inventory(&path).expect_err("missing inventory");
    assert!(matches!(error, InventoryError::Read { path: failed, .. } if failed == path));
}

#[test]
fn format_mismatch_is_rejected() {
    let error = parse_inventory(INVENTORY_FORMAT_MISMATCH_YAML).expect_err("format mismatch");
    assert!(matches!(
        error,
        InventoryError::Parse(YamlConfigError::UnsupportedFormat { got, expected })
            if got != INVENTORY_FORMAT && expected == INVENTORY_FORMAT
    ));
}

#[test]
fn unknown_field_is_rejected() {
    let error = parse_inventory(INVENTORY_UNKNOWN_FIELD_YAML).expect_err("unknown field");
    assert!(matches!(error, InventoryError::Parse(_)));
}

#[test]
fn malformed_yaml_is_rejected() {
    let error = parse_inventory(INVENTORY_PARSE_ERROR_YAML).expect_err("malformed inventory");
    assert!(matches!(error, InventoryError::Parse(_)));
}

#[test]
fn duplicate_device_names_are_rejected() {
    let error = parse_inventory(INVENTORY_DUPLICATE_NAME_YAML).expect_err("duplicate name");
    assert!(matches!(
        error,
        InventoryError::DuplicateName { name } if name == TEST_NODE_PUBLIC_ID
    ));
}

#[test]
fn empty_device_name_is_rejected() {
    let error = parse_inventory(INVENTORY_EMPTY_NAME_YAML).expect_err("empty name");
    assert!(matches!(error, InventoryError::EmptyName));
}

#[test]
fn label_without_otti_prefix_is_rejected() {
    let error = parse_inventory(INVENTORY_BAD_LABEL_KEY_YAML).expect_err("bad label key");
    assert!(matches!(
        error,
        InventoryError::InvalidLabelKey {
            key,
            prefix,
        } if key == TEST_INVALID_LABEL_KEY && prefix == LABEL_PREFIX
    ));
}

#[test]
fn zero_ttl_is_rejected() {
    let error = parse_inventory(INVENTORY_ZERO_TTL_YAML).expect_err("zero TTL");
    assert!(matches!(
        error,
        InventoryError::InvalidTtl { name } if name == TEST_NODE_PUBLIC_ID
    ));
}

#[test]
fn empty_ssh_destination_is_rejected() {
    let error = parse_inventory(INVENTORY_EMPTY_DESTINATION_YAML).expect_err("empty destination");
    assert!(matches!(
        error,
        InventoryError::InvalidTransport { name, .. } if name == TEST_NODE_PUBLIC_ID
    ));
}

#[test]
fn empty_adb_target_is_rejected() {
    let error = parse_inventory(INVENTORY_EMPTY_TARGET_YAML).expect_err("empty target");
    assert!(matches!(
        error,
        InventoryError::InvalidTransport { name, .. } if name == TEST_ADB_DEVICE_NAME
    ));
}

#[test]
fn inventory_metadata_is_parsed() {
    let inventory = parse_inventory(INVENTORY_METADATA_YAML).expect("valid metadata inventory");
    let device = &inventory.devices[0];
    assert_eq!(
        device
            .metadata
            .get(TEST_SECOND_METADATA_KEY)
            .map(String::as_str),
        Some(TEST_SECOND_METADATA_VALUE)
    );
    assert_eq!(
        device.metadata.get(TEST_METADATA_KEY).map(String::as_str),
        Some(TEST_INVENTORY_ROLE_METADATA_VALUE)
    );
}

#[test]
fn inventory_empty_metadata_key_is_rejected() {
    let error = parse_inventory(INVENTORY_METADATA_EMPTY_KEY_YAML).expect_err("empty metadata key");
    assert!(matches!(
        error,
        InventoryError::InvalidMetadataKey { key }
            if key == EMPTY_TEXT
    ));
}

#[test]
fn inventory_whitespace_metadata_key_is_rejected() {
    let error = parse_inventory(INVENTORY_METADATA_WHITESPACE_KEY_YAML)
        .expect_err("whitespace metadata key");
    assert!(matches!(
        error,
        InventoryError::InvalidMetadataKey { key }
            if key == TEST_INVENTORY_WHITESPACE_METADATA_KEY
    ));
}

#[test]
fn generated_schema_matches_committed_file() {
    let generated = serde_json::to_string_pretty(&build_inventory_schema())
        .expect("serialize inventory schema");
    let content = format!("{generated}\n");
    if std::env::var_os(INVENTORY_SCHEMA_UPDATE_ENVIRONMENT_VARIABLE).is_some() {
        std::fs::write(INVENTORY_SCHEMA_FILE_PATH, content).expect("write inventory.schema.json");
        return;
    }
    let committed =
        std::fs::read_to_string(INVENTORY_SCHEMA_FILE_PATH).expect("read inventory.schema.json");
    assert_eq!(
        committed, content,
        "inventory.schema.json is out of date; regenerate it with {INVENTORY_SCHEMA_UPDATE_ENVIRONMENT_VARIABLE}=1 cargo test -p otti-cli generated_schema_matches_committed_file"
    );
}

#[test]
fn invalid_device_name_is_rejected() {
    let error = parse_inventory(INVENTORY_INVALID_DEVICE_NAME_YAML).expect_err("invalid name");
    assert!(matches!(
        error,
        InventoryError::InvalidDeviceName { name } if name == TEST_INVALID_DEVICE_NAME
    ));
}

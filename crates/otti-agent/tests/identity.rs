//! Reporter identity, platform output parsing and weak identity persistence.

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use common::constant::*;
use otti_agent::constant::{IDENTITY_FILE_NAME, PERMISSION_BITS_MASK, PRIVATE_FILE_MODE};
use otti_agent::identity::{
    build_identity_keys, load_or_create_weak_identity, parse_ifconfig_mac_addresses,
    parse_ioreg_platform_uuid, parse_linux_mac_addresses, parse_machine_id,
    parse_smbios_identity_key,
};
use otti_api::constant::NODE_IDENTITY_HEX_LENGTH;
use otti_api::{IdentityKey, derive_node_identity, normalize_smbios_uuid};
use uuid::Uuid;

#[test]
fn valid_machine_id_derives_reporter_id() {
    let machine_id = parse_machine_id(MACHINE_ID_VALID_FIXTURE).expect("valid machine ID");
    assert_eq!(machine_id, MACHINE_ID_VALID.as_bytes());
    let reporter_id = derive_node_identity(&machine_id).expect("derived reporter ID");
    assert_eq!(reporter_id.len(), NODE_IDENTITY_HEX_LENGTH);
    assert!(
        reporter_id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    );
}

#[test]
fn uninitialized_and_empty_machine_ids_are_rejected() {
    assert_eq!(parse_machine_id(MACHINE_ID_UNINITIALIZED_FIXTURE), None);
    assert_eq!(parse_machine_id(MACHINE_ID_EMPTY_FIXTURE), None);
}

#[test]
fn ioreg_output_is_parsed_for_platform_uuid() {
    assert_eq!(
        parse_ioreg_platform_uuid(IOREG_PLATFORM_UUID_FIXTURE),
        Some(IOREG_PLATFORM_UUID_VALUE.to_owned())
    );
    assert_eq!(
        parse_ioreg_platform_uuid(IOREG_MISSING_PLATFORM_UUID_FIXTURE),
        None
    );
}

#[test]
fn smbios_uuid_is_normalized_and_placeholders_rejected() {
    let expected = IdentityKey::SmbiosUuid(Uuid::parse_str(TEST_SMBIOS_UUID).expect("UUID"));
    assert_eq!(
        parse_smbios_identity_key(PRODUCT_UUID_FIXTURE),
        Some(expected)
    );
    assert_eq!(
        parse_smbios_identity_key(PRODUCT_UUID_PLACEHOLDER_FIXTURE),
        None
    );
}

#[test]
fn ifconfig_addresses_are_filtered_normalized_and_sorted() {
    let addresses = parse_ifconfig_mac_addresses(IFCONFIG_FIXTURE);
    assert_eq!(addresses, EXPECTED_MAC_ADDRESSES);
    assert!(!addresses.contains(&TEST_LOOPBACK_MAC_ADDRESS.to_owned()));
}

#[test]
fn linux_sysfs_addresses_are_filtered_normalized_and_sorted() {
    let addresses = parse_linux_mac_addresses(Path::new(LINUX_SYSFS_FIXTURE_DIRECTORY))
        .expect("parse sysfs fixture");
    assert_eq!(addresses, EXPECTED_MAC_ADDRESSES);
    assert!(!addresses.contains(&TEST_LOOPBACK_MAC_ADDRESS.to_owned()));
}

#[test]
fn identity_keys_are_deduplicated_and_sorted() {
    let smbios = parse_smbios_identity_key(PRODUCT_UUID_FIXTURE).expect("smbios key");
    let mac_addresses = [
        TEST_MAC_ADDRESS_TWO.to_owned(),
        TEST_MAC_ADDRESS_ONE.to_owned(),
        TEST_MAC_ADDRESS_ONE.to_owned(),
        TEST_MAC_ADDRESS_TWO.to_owned(),
    ];
    let keys = build_identity_keys(Some(smbios.clone()), &mac_addresses);
    assert_eq!(
        keys,
        vec![
            smbios,
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_TWO.to_owned()),
        ]
    );
    let parsed_smbios = normalize_smbios_uuid(PRODUCT_UUID_FIXTURE).expect("normalized UUID");
    assert_eq!(
        IdentityKey::SmbiosUuid(parsed_smbios),
        parse_smbios_identity_key(PRODUCT_UUID_FIXTURE).expect("smbios key")
    );
}

#[test]
fn weak_identity_is_persisted_with_private_permissions() {
    let directory = tempfile::tempdir().expect("temp dir");
    let first = load_or_create_weak_identity(directory.path()).expect("weak identity");
    assert_eq!(first.len(), NODE_IDENTITY_HEX_LENGTH);
    assert!(
        first
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    );
    let second = load_or_create_weak_identity(directory.path()).expect("persisted identity");
    assert_eq!(first, second);

    let identity_path = directory.path().join(IDENTITY_FILE_NAME);
    let contents = std::fs::read_to_string(&identity_path).expect("read identity file");
    assert_eq!(contents.trim(), first);
    let mode = std::fs::metadata(&identity_path)
        .expect("identity metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS_MASK;
    assert_eq!(mode, PRIVATE_FILE_MODE);
}

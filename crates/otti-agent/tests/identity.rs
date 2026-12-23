//! Reporter identity, platform output parsing and weak identity persistence.

mod common;

use std::fs;
use std::path::Path;

use common::constant::*;
use otti_agent::constant::LINUX_SYSFS_ADDRESS_FILE_NAME;
use otti_agent::identity::{
    build_identity_keys, load_or_create_weak_identity, parse_ifconfig_mac_addresses,
    parse_ioreg_platform_uuid, parse_linux_mac_addresses, parse_machine_id,
    parse_smbios_identity_key,
};
use otti_api::constant::NODE_IDENTITY_HEX_LENGTH;
use otti_api::{IdentityKey, derive_node_identity, normalize_smbios_uuid};
use otti_shared::constant::{IDENTITY_FILE_NAME, PRIVATE_FILE_MODE};
use otti_test_support::constant::{
    MACHINE_ID_EMPTY_FIXTURE, MACHINE_ID_UNINITIALIZED_FIXTURE, MACHINE_ID_VALID_FIXTURE,
    TEST_MACHINE_ID,
};
use otti_test_support::get_mode;
use uuid::Uuid;

#[test]
fn valid_machine_id_derives_reporter_id() {
    let machine_id = parse_machine_id(MACHINE_ID_VALID_FIXTURE).expect("valid machine ID");
    assert_eq!(machine_id, TEST_MACHINE_ID.as_bytes());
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
    for virtual_address in IFCONFIG_VIRTUAL_MAC_ADDRESSES {
        assert!(!addresses.contains(&virtual_address.to_owned()));
    }
}

#[test]
fn linux_sysfs_addresses_are_filtered_normalized_and_sorted() {
    let addresses = parse_linux_mac_addresses(Path::new(LINUX_SYSFS_FIXTURE_DIRECTORY))
        .expect("parse sysfs fixture");
    assert_eq!(addresses, EXPECTED_MAC_ADDRESSES);
    assert!(!addresses.contains(&TEST_LOOPBACK_MAC_ADDRESS.to_owned()));
    for virtual_address in LINUX_SYSFS_VIRTUAL_MAC_ADDRESSES {
        assert!(!addresses.contains(&virtual_address.to_owned()));
    }
}

#[test]
fn linux_sysfs_regular_files_are_ignored() {
    let sysfs_directory = Path::new(LINUX_SYSFS_FIXTURE_DIRECTORY);
    assert!(
        sysfs_directory
            .join(LINUX_SYSFS_BONDING_MASTERS_FILE_NAME)
            .is_file()
    );
    let addresses =
        parse_linux_mac_addresses(sysfs_directory).expect("parse sysfs fixture with regular file");
    assert_eq!(addresses, EXPECTED_MAC_ADDRESSES);
}

#[test]
fn linux_sysfs_virtual_interface_changes_leave_identity_keys_unchanged() {
    let directory = tempfile::tempdir().expect("temp dir");
    let sysfs_directory = directory.path().join("net");
    copy_directory(Path::new(LINUX_SYSFS_FIXTURE_DIRECTORY), &sysfs_directory);

    let smbios = parse_smbios_identity_key(PRODUCT_UUID_FIXTURE);
    let baseline_addresses =
        parse_linux_mac_addresses(&sysfs_directory).expect("parse copied sysfs fixture");
    assert_eq!(baseline_addresses, EXPECTED_MAC_ADDRESSES);
    let baseline_keys = build_identity_keys(smbios.clone(), &baseline_addresses);

    let virtual_directory = sysfs_directory.join(TEST_TEMP_VIRTUAL_INTERFACE_NAME);
    fs::create_dir_all(&virtual_directory).expect("create virtual interface directory");
    fs::write(
        virtual_directory.join(LINUX_SYSFS_ADDRESS_FILE_NAME),
        format!("{TEST_TEMP_VIRTUAL_INTERFACE_MAC_ADDRESS}\n"),
    )
    .expect("write virtual interface address");
    let addresses_with_virtual =
        parse_linux_mac_addresses(&sysfs_directory).expect("parse sysfs with virtual interface");
    assert_eq!(addresses_with_virtual, baseline_addresses);
    assert_eq!(
        build_identity_keys(smbios.clone(), &addresses_with_virtual),
        baseline_keys
    );

    fs::remove_dir_all(&virtual_directory).expect("remove virtual interface directory");
    let addresses_after_removal =
        parse_linux_mac_addresses(&sysfs_directory).expect("parse sysfs after removal");
    assert_eq!(addresses_after_removal, baseline_addresses);
    assert_eq!(
        build_identity_keys(smbios, &addresses_after_removal),
        baseline_keys
    );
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
    assert_eq!(get_mode(&identity_path), PRIVATE_FILE_MODE);
}

fn copy_directory(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("create destination directory");
    for entry in fs::read_dir(source).expect("read source directory") {
        let entry = entry.expect("read directory entry");
        let destination_path = destination.join(entry.file_name());
        if entry.file_type().expect("read entry type").is_dir() {
            copy_directory(&entry.path(), &destination_path);
        } else {
            fs::copy(entry.path(), destination_path).expect("copy fixture file");
        }
    }
}

//! Proxy reporter identity, state storage and report building.

mod common;

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use common::constant::*;
use otti_api::constant::{NODE_IDENTITY_HEX_LENGTH, NODE_KIND_DEVICE, REPORT_FORMAT};
use otti_api::{IdentityKey, Report, Timestamp, derive_node_identity};
use otti_cli::constant::{
    PERMISSION_BITS_MASK, PRIVATE_DIRECTORY_MODE, PRIVATE_FILE_MODE, PROXY_DIRECTORY_NAME,
    PROXY_IDENTITY_FILE_SUFFIX, PROXY_REPORT_SEQUENCE, PROXY_TOKEN_FILE_SUFFIX,
    PROXY_TRANSPORT_METADATA_KEY, STATE_FILE_TEMP_SUFFIX, TRANSPORT_NAME_ADB, TRANSPORT_NAME_SSH,
};
use otti_cli::inventory::{InventoryDevice, TransportConfig};
use otti_cli::probe::ProbeObservation;
use otti_cli::proxy::{
    ProxyReporterIdentity, ProxyState, ProxyStateError, build_declared_device_metadata,
    build_proxy_report, derive_proxy_reporter_identity, read_private_file,
};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

fn get_mode(path: &Path) -> u32 {
    std::fs::metadata(path)
        .expect("path metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS_MASK
}

fn build_rich_observation() -> ProbeObservation {
    ProbeObservation {
        machine_id: Some(TEST_MACHINE_ID.to_owned()),
        product_uuid: Some(TEST_PRODUCT_UUID.parse().expect("synthetic UUID")),
        serial: Some(TEST_PRODUCT_SERIAL.to_owned()),
        model: None,
        mac_addresses: vec![
            TEST_MAC_ADDRESS_ONE.to_owned(),
            TEST_MAC_ADDRESS_TWO.to_owned(),
        ],
        properties: BTreeMap::new(),
        otti_agent_installed: false,
    }
}

fn build_device(transport: TransportConfig) -> InventoryDevice {
    let mut labels = BTreeMap::new();
    labels.insert(
        TEST_INVENTORY_LABEL_KEY.to_owned(),
        TEST_INVENTORY_LABEL_VALUE.to_owned(),
    );
    InventoryDevice {
        name: TEST_NODE_PUBLIC_ID.to_owned(),
        kind: NODE_KIND_DEVICE.to_owned(),
        labels,
        metadata: BTreeMap::new(),
        ttl_seconds: TEST_INVENTORY_TTL_SECONDS,
        transport,
    }
}

fn build_identity(identity_weak: bool) -> ProxyReporterIdentity {
    ProxyReporterIdentity {
        reporter_id: TEST_MACHINE_ID.to_owned(),
        identity_weak,
        identity_keys: vec![
            IdentityKey::SmbiosUuid(TEST_PRODUCT_UUID.parse().expect("synthetic UUID")),
            IdentityKey::Serial(TEST_PRODUCT_SERIAL.to_owned()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned()),
        ],
    }
}

#[test]
fn machine_id_takes_precedence_for_reporter_identity() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let identity =
        derive_proxy_reporter_identity(&build_rich_observation(), &state, TEST_NODE_PUBLIC_ID)
            .expect("derive identity");
    let expected_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    assert_eq!(identity.reporter_id, expected_reporter);
    assert!(!identity.identity_weak);
    assert_eq!(
        identity.identity_keys,
        vec![
            IdentityKey::SmbiosUuid(TEST_PRODUCT_UUID.parse().expect("synthetic UUID")),
            IdentityKey::Serial(TEST_PRODUCT_SERIAL.to_owned()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_TWO.to_owned()),
        ]
    );
}

#[test]
fn strong_serial_is_next_reporter_identity_source() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let mut observation = build_rich_observation();
    observation.machine_id = None;
    let identity = derive_proxy_reporter_identity(&observation, &state, TEST_NODE_PUBLIC_ID)
        .expect("derive identity");
    let expected_reporter =
        derive_node_identity(TEST_PRODUCT_SERIAL.as_bytes()).expect("derived reporter ID");
    assert_eq!(identity.reporter_id, expected_reporter);
    assert!(!identity.identity_weak);
}

#[test]
fn weak_identity_is_used_when_no_strong_source_exists() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let mut observation = build_rich_observation();
    observation.machine_id = None;
    observation.serial = None;
    observation.product_uuid = None;
    let identity = derive_proxy_reporter_identity(&observation, &state, TEST_NODE_PUBLIC_ID)
        .expect("derive identity");
    assert!(identity.identity_weak);
    assert_eq!(identity.reporter_id.len(), NODE_IDENTITY_HEX_LENGTH);
    assert!(
        identity
            .reporter_id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    );
    assert_eq!(
        identity.identity_keys,
        vec![
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_TWO.to_owned()),
        ]
    );
}

#[test]
fn weak_identity_is_stable_across_state_reopen() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let mut observation = build_rich_observation();
    observation.machine_id = None;
    observation.serial = None;
    let first = {
        let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
        derive_proxy_reporter_identity(&observation, &state, TEST_NODE_PUBLIC_ID)
            .expect("derive identity")
    };
    let second = {
        let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
        derive_proxy_reporter_identity(&observation, &state, TEST_NODE_PUBLIC_ID)
            .expect("derive identity")
    };
    assert_eq!(first.reporter_id, second.reporter_id);
    assert!(first.identity_weak);
}

#[test]
fn proxy_state_paths_live_under_proxy_directory() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state_dir = temp_dir.path().join(TEST_STATE_DIRECTORY_NAME);
    let state = ProxyState::open(&state_dir).expect("open proxy state");
    let proxy_directory = state_dir.join(PROXY_DIRECTORY_NAME);
    assert_eq!(state.get_state_directory(), state_dir.as_path());
    assert_eq!(state.get_proxy_directory(), proxy_directory);
    assert_eq!(
        state.get_token_path(TEST_NODE_PUBLIC_ID),
        proxy_directory.join(format!("{TEST_NODE_PUBLIC_ID}{PROXY_TOKEN_FILE_SUFFIX}"))
    );
    assert_eq!(
        state.get_identity_path(TEST_NODE_PUBLIC_ID),
        proxy_directory.join(format!("{TEST_NODE_PUBLIC_ID}{PROXY_IDENTITY_FILE_SUFFIX}"))
    );
    assert_eq!(get_mode(&state_dir), PRIVATE_DIRECTORY_MODE);
    assert_eq!(get_mode(&proxy_directory), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn collect_token_round_trips_with_private_permissions() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    assert_eq!(
        state
            .load_collect_token(TEST_NODE_PUBLIC_ID)
            .expect("load initial token"),
        None
    );
    state
        .store_collect_token(TEST_NODE_PUBLIC_ID, TEST_COLLECT_TOKEN)
        .expect("store collect token");
    assert_eq!(
        state
            .load_collect_token(TEST_NODE_PUBLIC_ID)
            .expect("load stored token"),
        Some(TEST_COLLECT_TOKEN.to_owned())
    );
    let token_path = state.get_token_path(TEST_NODE_PUBLIC_ID);
    assert_eq!(get_mode(&token_path), PRIVATE_FILE_MODE);
    let temp_path = state.get_proxy_directory().join(format!(
        "{TEST_NODE_PUBLIC_ID}{PROXY_TOKEN_FILE_SUFFIX}{STATE_FILE_TEMP_SUFFIX}"
    ));
    assert!(!temp_path.exists());
}

#[test]
fn storing_empty_collect_token_is_rejected() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let error = state
        .store_collect_token(TEST_NODE_PUBLIC_ID, "   ")
        .expect_err("empty token");
    assert!(matches!(error, ProxyStateError::InvalidCollectToken { .. }));
}

#[test]
fn weak_identity_file_round_trips_with_private_permissions() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let identity = state
        .load_or_create_weak_identity(TEST_NODE_PUBLIC_ID)
        .expect("create weak identity");
    let identity_path = state.get_identity_path(TEST_NODE_PUBLIC_ID);
    assert_eq!(
        std::fs::read_to_string(&identity_path).expect("read identity file"),
        identity
    );
    assert_eq!(get_mode(&identity_path), PRIVATE_FILE_MODE);
    assert_eq!(
        state
            .load_or_create_weak_identity(TEST_NODE_PUBLIC_ID)
            .expect("reload weak identity"),
        identity
    );
}

#[test]
fn proxy_report_carries_proxy_fields_and_subject() {
    let device = build_device(TransportConfig::Ssh {
        destination: TEST_SSH_DESTINATION.to_owned(),
    });
    let identity = build_identity(false);
    let instance_id: Uuid = TEST_REPORT_INSTANCE_ID
        .parse()
        .expect("synthetic instance ID");
    let sent_at = Timestamp(
        OffsetDateTime::parse(TEST_REPORT_SENT_AT, &Rfc3339).expect("synthetic timestamp"),
    );
    let report = build_proxy_report(&device, &identity, instance_id, sent_at);
    assert_eq!(report.format, REPORT_FORMAT);
    assert_eq!(report.instance_id, instance_id);
    assert_eq!(report.sequence, PROXY_REPORT_SEQUENCE);
    assert_eq!(report.sent_at, sent_at);
    assert_eq!(report.ttl_seconds, Some(device.ttl_seconds));
    assert!(!report.identity_weak);
    assert!(report.children.is_empty());
    assert_eq!(report.subject.key, device.name);
    assert_eq!(report.subject.name, device.name);
    assert_eq!(report.subject.kind, device.kind);
    assert_eq!(report.subject.group, None);
    assert_eq!(report.subject.identity_keys, identity.identity_keys);
    assert_eq!(report.subject.labels, device.labels);
    assert_eq!(
        report.subject.metadata.get(PROXY_TRANSPORT_METADATA_KEY),
        Some(&serde_json::Value::String(TRANSPORT_NAME_SSH.to_owned()))
    );
}

#[test]
fn proxy_report_carries_declared_device_metadata() {
    let mut device = build_device(TransportConfig::Ssh {
        destination: TEST_SSH_DESTINATION.to_owned(),
    });
    device.metadata.insert(
        TEST_INVENTORY_METADATA_KEY.to_owned(),
        TEST_INVENTORY_METADATA_VALUE.to_owned(),
    );
    let identity = build_identity(false);
    let instance_id: Uuid = TEST_REPORT_INSTANCE_ID
        .parse()
        .expect("synthetic instance ID");
    let sent_at = Timestamp(
        OffsetDateTime::parse(TEST_REPORT_SENT_AT, &Rfc3339).expect("synthetic timestamp"),
    );
    let report = build_proxy_report(&device, &identity, instance_id, sent_at);
    assert_eq!(
        report
            .subject
            .metadata
            .get(TEST_INVENTORY_METADATA_KEY)
            .and_then(serde_json::Value::as_str),
        Some(TEST_INVENTORY_METADATA_VALUE)
    );
    assert_eq!(
        report.subject.metadata.get(PROXY_TRANSPORT_METADATA_KEY),
        Some(&serde_json::Value::String(TRANSPORT_NAME_SSH.to_owned()))
    );
}

#[test]
fn proxy_transport_metadata_wins_over_declared_value() {
    let mut device = build_device(TransportConfig::Ssh {
        destination: TEST_SSH_DESTINATION.to_owned(),
    });
    device.metadata.insert(
        PROXY_TRANSPORT_METADATA_KEY.to_owned(),
        TRANSPORT_NAME_ADB.to_owned(),
    );
    let identity = build_identity(false);
    let instance_id: Uuid = TEST_REPORT_INSTANCE_ID
        .parse()
        .expect("synthetic instance ID");
    let sent_at = Timestamp(
        OffsetDateTime::parse(TEST_REPORT_SENT_AT, &Rfc3339).expect("synthetic timestamp"),
    );
    let report = build_proxy_report(&device, &identity, instance_id, sent_at);
    assert_eq!(
        report.subject.metadata.get(PROXY_TRANSPORT_METADATA_KEY),
        Some(&serde_json::Value::String(TRANSPORT_NAME_SSH.to_owned()))
    );
}

#[test]
fn declared_device_metadata_converts_values_and_skips_reserved() {
    let declared = BTreeMap::from([
        (
            TEST_INVENTORY_METADATA_KEY.to_owned(),
            TEST_INVENTORY_METADATA_VALUE.to_owned(),
        ),
        (
            TEST_INVENTORY_ROLE_METADATA_KEY.to_owned(),
            TEST_INVENTORY_ROLE_METADATA_VALUE.to_owned(),
        ),
        (
            PROXY_TRANSPORT_METADATA_KEY.to_owned(),
            TRANSPORT_NAME_ADB.to_owned(),
        ),
    ]);
    let metadata = build_declared_device_metadata(&declared);
    assert_eq!(metadata.len(), 2);
    assert_eq!(
        metadata.get(TEST_INVENTORY_METADATA_KEY),
        Some(&serde_json::Value::String(
            TEST_INVENTORY_METADATA_VALUE.to_owned()
        ))
    );
    assert_eq!(
        metadata.get(TEST_INVENTORY_ROLE_METADATA_KEY),
        Some(&serde_json::Value::String(
            TEST_INVENTORY_ROLE_METADATA_VALUE.to_owned()
        ))
    );
    assert!(!metadata.contains_key(PROXY_TRANSPORT_METADATA_KEY));
}

#[test]
fn adb_proxy_report_marks_transport_metadata() {
    let device = build_device(TransportConfig::Adb {
        target: TEST_ADB_EXPLICIT_TARGET.to_owned(),
    });
    let identity = build_identity(true);
    let instance_id: Uuid = TEST_REPORT_INSTANCE_ID
        .parse()
        .expect("synthetic instance ID");
    let sent_at = Timestamp(
        OffsetDateTime::parse(TEST_REPORT_SENT_AT, &Rfc3339).expect("synthetic timestamp"),
    );
    let report = build_proxy_report(&device, &identity, instance_id, sent_at);
    assert!(report.identity_weak);
    assert_eq!(
        report.subject.metadata.get(PROXY_TRANSPORT_METADATA_KEY),
        Some(&serde_json::Value::String(TRANSPORT_NAME_ADB.to_owned()))
    );
    assert_eq!(
        report.subject.liveness,
        otti_api::Liveness {
            running: true,
            replicas: 1,
            running_replicas: 1,
        }
    );
}

#[test]
fn report_fixture_matches_built_proxy_report() {
    let device = build_device(TransportConfig::Ssh {
        destination: TEST_SSH_DESTINATION.to_owned(),
    });
    let identity = build_identity(false);
    let instance_id: Uuid = TEST_REPORT_INSTANCE_ID
        .parse()
        .expect("synthetic instance ID");
    let sent_at = Timestamp(
        OffsetDateTime::parse(TEST_REPORT_SENT_AT, &Rfc3339).expect("synthetic timestamp"),
    );
    let report = build_proxy_report(&device, &identity, instance_id, sent_at);
    let expected: Report = serde_json::from_str(PROXY_REPORT_JSON).expect("proxy report fixture");
    assert_eq!(report, expected);
}

#[test]
fn existing_state_directory_permissions_are_preserved() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state_dir = temp_dir.path().join(TEST_EXISTING_STATE_DIRECTORY_NAME);
    std::fs::create_dir(&state_dir).expect("create existing state directory");
    std::fs::set_permissions(
        &state_dir,
        std::fs::Permissions::from_mode(EXISTING_STATE_DIRECTORY_MODE),
    )
    .expect("set existing state directory permissions");
    let state = ProxyState::open(&state_dir).expect("open proxy state");
    assert_eq!(get_mode(&state_dir), EXISTING_STATE_DIRECTORY_MODE);
    assert_eq!(
        get_mode(&state.get_proxy_directory()),
        PRIVATE_DIRECTORY_MODE
    );
}

#[test]
fn existing_permissive_proxy_directory_becomes_private() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state_dir = temp_dir.path().join(TEST_STATE_DIRECTORY_NAME);
    let proxy_directory = state_dir.join(PROXY_DIRECTORY_NAME);
    std::fs::create_dir(&state_dir).expect("create state directory");
    std::fs::set_permissions(
        &state_dir,
        std::fs::Permissions::from_mode(PRIVATE_DIRECTORY_MODE),
    )
    .expect("set state directory permissions");
    std::fs::create_dir(&proxy_directory).expect("create proxy directory");
    std::fs::set_permissions(
        &proxy_directory,
        std::fs::Permissions::from_mode(EXISTING_STATE_DIRECTORY_MODE),
    )
    .expect("set proxy directory permissions");
    let state = ProxyState::open(&state_dir).expect("open proxy state");
    assert_eq!(state.get_proxy_directory(), proxy_directory);
    assert_eq!(get_mode(&state_dir), PRIVATE_DIRECTORY_MODE);
    assert_eq!(get_mode(&proxy_directory), PRIVATE_DIRECTORY_MODE);
}

#[test]
fn load_collect_token_rejects_permissive_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let token_path = state.get_token_path(TEST_NODE_PUBLIC_ID);
    std::fs::write(&token_path, TEST_COLLECT_TOKEN).expect("write token");
    std::fs::set_permissions(
        &token_path,
        std::fs::Permissions::from_mode(PERMISSIVE_FILE_MODE),
    )
    .expect("set permissive permissions");
    let error = state
        .load_collect_token(TEST_NODE_PUBLIC_ID)
        .expect_err("permissive token file");
    assert!(matches!(error, ProxyStateError::InvalidCollectToken { .. }));
}

#[test]
fn load_collect_token_rejects_symlink() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let target_path = temp_dir.path().join(TEST_NODE_PUBLIC_ID);
    std::fs::write(&target_path, TEST_COLLECT_TOKEN).expect("write token target");
    std::fs::set_permissions(
        &target_path,
        std::fs::Permissions::from_mode(PRIVATE_FILE_MODE),
    )
    .expect("set target permissions");
    let token_path = state.get_token_path(TEST_NODE_PUBLIC_ID);
    std::os::unix::fs::symlink(&target_path, &token_path).expect("create token symlink");
    let error = state
        .load_collect_token(TEST_NODE_PUBLIC_ID)
        .expect_err("symlink token file");
    assert!(matches!(error, ProxyStateError::InvalidCollectToken { .. }));
}

#[test]
fn load_or_create_weak_identity_rejects_symlink() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let target_path = temp_dir.path().join(TEST_IDENTITY_TARGET_FILE_NAME);
    std::fs::write(&target_path, TEST_MACHINE_ID).expect("write identity target");
    std::fs::set_permissions(
        &target_path,
        std::fs::Permissions::from_mode(PRIVATE_FILE_MODE),
    )
    .expect("set target permissions");
    let identity_path = state.get_identity_path(TEST_NODE_PUBLIC_ID);
    std::os::unix::fs::symlink(&target_path, &identity_path).expect("create identity symlink");
    let error = state
        .load_or_create_weak_identity(TEST_NODE_PUBLIC_ID)
        .expect_err("symlink identity file");
    assert!(matches!(
        error,
        ProxyStateError::InvalidIdentity { path } if path == identity_path
    ));
}

#[test]
fn load_or_create_weak_identity_rejects_non_regular_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let identity_path = state.get_identity_path(TEST_NODE_PUBLIC_ID);
    std::fs::create_dir(&identity_path).expect("create identity directory");
    let error = state
        .load_or_create_weak_identity(TEST_NODE_PUBLIC_ID)
        .expect_err("non-regular identity file");
    assert!(matches!(
        error,
        ProxyStateError::InvalidIdentity { path } if path == identity_path
    ));
}

#[test]
fn load_or_create_weak_identity_rejects_permissive_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let identity_path = state.get_identity_path(TEST_NODE_PUBLIC_ID);
    std::fs::write(&identity_path, TEST_MACHINE_ID).expect("write identity file");
    std::fs::set_permissions(
        &identity_path,
        std::fs::Permissions::from_mode(PERMISSIVE_FILE_MODE),
    )
    .expect("set permissive permissions");
    let error = state
        .load_or_create_weak_identity(TEST_NODE_PUBLIC_ID)
        .expect_err("permissive identity file");
    assert!(matches!(
        error,
        ProxyStateError::InvalidIdentity { path } if path == identity_path
    ));
}

#[test]
fn read_private_file_reads_private_regular_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let path = state.get_identity_path(TEST_NODE_PUBLIC_ID);
    std::fs::write(&path, TEST_MACHINE_ID).expect("write private file");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(PRIVATE_FILE_MODE))
        .expect("set private permissions");
    assert_eq!(
        read_private_file(&path).expect("read private file"),
        TEST_MACHINE_ID
    );
}

#[test]
fn read_private_file_rejects_permissive_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let path = state.get_identity_path(TEST_NODE_PUBLIC_ID);
    std::fs::write(&path, TEST_MACHINE_ID).expect("write permissive file");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(PERMISSIVE_FILE_MODE))
        .expect("set permissive permissions");
    assert!(read_private_file(&path).is_err());
}

#[test]
fn read_private_file_rejects_symlink() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = ProxyState::open(temp_dir.path()).expect("open proxy state");
    let target_path = temp_dir.path().join(TEST_IDENTITY_TARGET_FILE_NAME);
    std::fs::write(&target_path, TEST_MACHINE_ID).expect("write identity target");
    std::fs::set_permissions(
        &target_path,
        std::fs::Permissions::from_mode(PRIVATE_FILE_MODE),
    )
    .expect("set target permissions");
    let path = state.get_identity_path(TEST_NODE_PUBLIC_ID);
    std::os::unix::fs::symlink(&target_path, &path).expect("create identity symlink");
    assert!(read_private_file(&path).is_err());
}

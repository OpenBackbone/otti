//! VMware Fusion `vmrun` output, `.vmx` parsing and collector behavior.

mod common;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use common::constant::*;
use otti_agent::constant::{VM_KEY_PREFIX, VMRUN_COMMAND, VMRUN_FUSION_LIST_ARGUMENTS};
use otti_agent::fusion::{
    FusionCollector, VmrunRunner, parse_smbios_wire_uuid, parse_vmrun_list_output, parse_vmx_file,
    parse_vmx_node,
};
use otti_api::constant::NODE_KIND_VM;
use otti_api::{CollectError, Collector, IdentityKey, Liveness};
use uuid::Uuid;

struct FakeVmrunRunner {
    result: Result<String, CollectError>,
    calls: Mutex<Vec<(PathBuf, Vec<String>)>>,
}

impl FakeVmrunRunner {
    fn new(result: Result<String, CollectError>) -> Self {
        Self {
            result,
            calls: Mutex::new(Vec::new()),
        }
    }

    fn get_calls(&self) -> Vec<(PathBuf, Vec<String>)> {
        self.calls.lock().expect("calls lock").clone()
    }
}

impl VmrunRunner for FakeVmrunRunner {
    fn run_command(&self, program: &Path, arguments: &[&str]) -> Result<String, CollectError> {
        let recorded_arguments = arguments
            .iter()
            .map(|argument| (*argument).to_owned())
            .collect();
        self.calls
            .lock()
            .expect("calls lock")
            .push((program.to_path_buf(), recorded_arguments));
        match &self.result {
            Ok(output) => Ok(output.clone()),
            Err(CollectError::Unavailable(message)) => {
                Err(CollectError::Unavailable(message.clone()))
            }
            Err(CollectError::Unreadable(message)) => {
                Err(CollectError::Unreadable(message.clone()))
            }
        }
    }
}

fn build_vmrun_list_fixture() -> String {
    FUSION_VMRUN_LIST_FIXTURE.replace(FUSION_VMX_DIRECTORY_PLACEHOLDER, FUSION_FIXTURE_DIRECTORY)
}

fn parse_expected_uuid() -> Uuid {
    Uuid::parse_str(TEST_FUSION_UUID_CANONICAL).expect("canonical test UUID")
}

fn build_fusion_collector(result: Result<String, CollectError>) -> FusionCollector {
    let runner = Arc::new(FakeVmrunRunner::new(result));
    FusionCollector::with_runner(PathBuf::from(VMRUN_COMMAND), runner)
}

#[test]
fn vmrun_list_output_parses_running_vmx_paths() {
    let paths =
        parse_vmrun_list_output(&build_vmrun_list_fixture()).expect("parse running VM list");
    let fixture_directory = PathBuf::from(FUSION_FIXTURE_DIRECTORY);
    assert_eq!(
        paths,
        vec![
            fixture_directory.join(FUSION_VMX_FILE_A2),
            fixture_directory.join(FUSION_VMX_FILE_A1),
        ]
    );
}

#[test]
fn vmrun_list_output_handles_zero_and_rejects_empty_or_malformed() {
    assert_eq!(
        parse_vmrun_list_output(FUSION_VMRUN_LIST_ZERO_FIXTURE).expect("zero running VMs"),
        Vec::<PathBuf>::new()
    );
    assert!(matches!(
        parse_vmrun_list_output(FUSION_VMRUN_LIST_EMPTY_FIXTURE),
        Err(CollectError::Unreadable(_))
    ));
    assert!(matches!(
        parse_vmrun_list_output(
            &FUSION_VMRUN_LIST_MALFORMED_FIXTURE
                .replace(FUSION_VMX_DIRECTORY_PLACEHOLDER, FUSION_FIXTURE_DIRECTORY,)
        ),
        Err(CollectError::Unreadable(_))
    ));
}

#[test]
fn smbios_wire_uuid_is_converted_to_canonical_uuid() {
    assert_eq!(
        parse_smbios_wire_uuid(TEST_FUSION_UUID_RAW),
        Some(parse_expected_uuid())
    );
    assert_eq!(parse_smbios_wire_uuid(TEST_FUSION_UUID_INVALID), None);
    assert_eq!(parse_smbios_wire_uuid(TEST_FUSION_UUID_NIL_RAW), None);
}

#[test]
fn vmx_node_extracts_name_uuid_and_preferred_normalized_macs() {
    let vmx_path = Path::new(FUSION_FIXTURE_DIRECTORY).join(FUSION_VMX_FILE_A1);
    let node = parse_vmx_node(FUSION_VMX_A1, &vmx_path);
    assert_eq!(node.name, FUSION_VM_NAME_A1);
    assert_eq!(
        node.identity_keys,
        vec![
            IdentityKey::SmbiosUuid(parse_expected_uuid()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_TWO.to_owned()),
        ]
    );
}

#[test]
fn vmx_node_skips_invalid_or_missing_uuid_and_falls_back_to_file_stem() {
    let invalid_path = Path::new(FUSION_FIXTURE_DIRECTORY).join(FUSION_VMX_FILE_A2);
    let invalid_node = parse_vmx_node(FUSION_VMX_A2, &invalid_path);
    assert_eq!(invalid_node.name, FUSION_VM_NAME_A2);
    assert_eq!(
        invalid_node.identity_keys,
        vec![IdentityKey::MacAddress(TEST_MAC_ADDRESS_THREE.to_owned())]
    );

    let missing_path = Path::new(FUSION_FIXTURE_DIRECTORY).join(FUSION_VMX_FILE_A3);
    let missing_node = parse_vmx_node(FUSION_VMX_A3, &missing_path);
    assert_eq!(missing_node.name, FUSION_VM_NAME_A3);
    assert_eq!(
        missing_node.identity_keys,
        vec![IdentityKey::MacAddress(TEST_MAC_ADDRESS_FOUR.to_owned())]
    );
}

#[test]
fn unreadable_vmx_file_is_reported_as_unreadable() {
    let missing_path = Path::new(FUSION_FIXTURE_DIRECTORY).join(FUSION_MISSING_VMX_FILE);
    assert!(matches!(
        parse_vmx_file(&missing_path),
        Err(CollectError::Unreadable(_))
    ));
}

#[test]
fn collector_returns_sorted_vm_nodes_with_expected_fields() {
    let result = Ok(build_vmrun_list_fixture());
    let runner = Arc::new(FakeVmrunRunner::new(result));
    let collector =
        FusionCollector::with_runner(PathBuf::from(VMRUN_COMMAND), Arc::clone(&runner) as _);
    let nodes = collector.collect_nodes().expect("collect fusion nodes");
    let keys: Vec<String> = nodes.iter().map(|node| node.get_key()).collect();
    assert_eq!(
        keys,
        vec![
            format!("{VM_KEY_PREFIX}{FUSION_VM_NAME_A1}"),
            format!("{VM_KEY_PREFIX}{FUSION_VM_NAME_A2}"),
        ]
    );
    let first = &nodes[0];
    assert_eq!(first.get_kind(), NODE_KIND_VM);
    assert_eq!(first.get_name(), FUSION_VM_NAME_A1);
    assert_eq!(first.get_group(), None);
    assert_eq!(
        first.get_liveness(),
        Liveness {
            running: true,
            replicas: 1,
            running_replicas: 1,
        }
    );
    assert!(first.get_labels().is_empty());
    assert_eq!(
        first.get_identity_keys(),
        vec![
            IdentityKey::SmbiosUuid(parse_expected_uuid()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_TWO.to_owned()),
        ]
    );
    assert!(first.get_starts_after().is_empty());
    assert!(first.get_metadata().is_empty());

    let calls = runner.get_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, PathBuf::from(VMRUN_COMMAND));
    let expected_arguments: Vec<String> = VMRUN_FUSION_LIST_ARGUMENTS
        .iter()
        .map(|argument| (*argument).to_owned())
        .collect();
    assert_eq!(calls[0].1, expected_arguments);
}

#[test]
fn collector_reports_malformed_output_as_unreadable() {
    let collector = build_fusion_collector(Ok(FUSION_VMRUN_LIST_MALFORMED_FIXTURE.to_owned()));
    assert!(matches!(
        collector.collect_nodes(),
        Err(CollectError::Unreadable(_))
    ));
}

#[test]
fn collector_reports_missing_vmx_as_unreadable() {
    let collector = build_fusion_collector(Ok(FUSION_VMRUN_LIST_MISSING_VMX_FIXTURE.to_owned()));
    assert!(matches!(
        collector.collect_nodes(),
        Err(CollectError::Unreadable(_))
    ));
}

#[test]
fn collector_reports_command_failure_as_unavailable() {
    let collector = build_fusion_collector(Err(CollectError::Unavailable(
        SYNTHETIC_COLLECTOR_FAILURE.to_owned(),
    )));
    assert!(matches!(
        collector.collect_nodes(),
        Err(CollectError::Unavailable(message)) if message == SYNTHETIC_COLLECTOR_FAILURE
    ));
}

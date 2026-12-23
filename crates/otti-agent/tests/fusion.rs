//! VMware Fusion `vmrun` output, `.vmx` parsing and collector behavior.

mod common;

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::build_test_self_node;
use common::constant::*;
use otti_agent::constant::{
    VM_KEY_PREFIX, VMRUN_COMMAND, VMRUN_DUPLICATE_VM_ERROR_PREFIX, VMRUN_EXIT_ERROR_PREFIX,
    VMRUN_FUSION_LIST_ARGUMENTS, VMRUN_LIST_COUNT_MISMATCH_ERROR, VMRUN_LIST_PATH_ERROR,
    VMRUN_OUTPUT_ENCODING_ERROR_PREFIX, VMRUN_SPAWN_ERROR_PREFIX, VMX_KEY_VALUE_SEPARATOR,
    VMX_UUID_BIOS_KEY, VMX_VALUE_QUOTE,
};
use otti_agent::fusion::{
    FusionCollector, SystemVmrunRunner, VmrunRunner, parse_smbios_wire_uuid,
    parse_vmrun_list_output, parse_vmx_file, parse_vmx_node,
};
use otti_agent::snapshot::SnapshotBuilder;
use otti_api::constant::NODE_KIND_VM;
use otti_api::{CollectError, Collector, IdentityKey, Liveness, Timestamp};
use otti_shared::process::{CommandError, CommandOutput, run_bounded_command};
use otti_test_support::constant::{
    COMMAND_TEST_DESCENDANT_SCRIPT, COMMAND_TEST_HUNG_SCRIPT, COMMAND_TEST_INVALID_UTF8_SCRIPT,
    COMMAND_TEST_MISSING_PROGRAM_PATH, COMMAND_TEST_PROMPT_RETURN_MILLISECONDS,
    COMMAND_TEST_SHELL_COMMAND_FLAG, COMMAND_TEST_SHELL_PROGRAM, COMMAND_TEST_SUCCESS_OUTPUT,
    COMMAND_TEST_SUCCESS_SCRIPT, COMMAND_TEST_TIMEOUT_MILLISECONDS,
};
use time::OffsetDateTime;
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

struct SequenceVmrunRunner {
    results: Mutex<VecDeque<Result<String, CollectError>>>,
}

impl SequenceVmrunRunner {
    fn new(results: Vec<Result<String, CollectError>>) -> Self {
        Self {
            results: Mutex::new(VecDeque::from(results)),
        }
    }
}

impl VmrunRunner for SequenceVmrunRunner {
    fn run_command(&self, _program: &Path, _arguments: &[&str]) -> Result<String, CollectError> {
        self.results
            .lock()
            .expect("results lock")
            .pop_front()
            .expect("scripted vmrun result")
    }
}

fn build_vmrun_list_fixture() -> String {
    FUSION_VMRUN_LIST_FIXTURE.replace(FUSION_VMX_DIRECTORY_PLACEHOLDER, FUSION_FIXTURE_DIRECTORY)
}

fn get_expected_running_vm_paths() -> Vec<PathBuf> {
    let fixture_directory = PathBuf::from(FUSION_FIXTURE_DIRECTORY);
    vec![
        fixture_directory.join(FUSION_VMX_FILE_A2),
        fixture_directory.join(FUSION_VMX_FILE_A1),
    ]
}

fn parse_expected_uuid() -> Uuid {
    Uuid::parse_str(TEST_FUSION_UUID_CANONICAL).expect("canonical test UUID")
}

fn get_fixture_uuid_bios_raw() -> &'static str {
    FUSION_VMX_A1
        .lines()
        .find_map(|line| {
            let (key, value) = line.split_once(VMX_KEY_VALUE_SEPARATOR)?;
            (key.trim() == VMX_UUID_BIOS_KEY).then(|| value.trim().trim_matches(VMX_VALUE_QUOTE))
        })
        .expect("uuid.bios in Fusion VMX fixture")
}

fn build_fusion_collector(result: Result<String, CollectError>) -> FusionCollector {
    let runner = Arc::new(FakeVmrunRunner::new(result));
    FusionCollector::with_runner(PathBuf::from(VMRUN_COMMAND), runner)
}

fn build_duplicate_name_list(temp_directory: &Path) -> String {
    let first_path = temp_directory.join(FUSION_DUPLICATE_VMX_FILE_ONE);
    let second_path = temp_directory.join(FUSION_DUPLICATE_VMX_FILE_TWO);
    std::fs::write(&first_path, FUSION_VMX_A1).expect("write first duplicate VMX");
    std::fs::write(&second_path, FUSION_VMX_DUPLICATE_NAME).expect("write second duplicate VMX");
    FUSION_VMRUN_LIST_DUPLICATE_NAMES_FIXTURE.replace(
        FUSION_VMX_DIRECTORY_PLACEHOLDER,
        temp_directory.to_str().expect("UTF-8 temp directory path"),
    )
}

#[test]
fn vmrun_list_output_parses_running_vmx_paths() {
    let paths =
        parse_vmrun_list_output(&build_vmrun_list_fixture()).expect("parse running VM list");
    assert_eq!(paths, get_expected_running_vm_paths());
}

#[test]
fn vmrun_list_output_parses_crlf_fixture() {
    let list = FUSION_VMRUN_LIST_CRLF_FIXTURE
        .replace(FUSION_VMX_DIRECTORY_PLACEHOLDER, FUSION_FIXTURE_DIRECTORY);
    let paths = parse_vmrun_list_output(&list).expect("parse CRLF running VM list");
    assert_eq!(paths, get_expected_running_vm_paths());
}

#[test]
fn vmrun_list_output_preserves_spaces_in_listed_path() {
    let paths =
        parse_vmrun_list_output(FUSION_VMRUN_LIST_SPACES_FIXTURE).expect("parse spaced VM path");
    assert_eq!(paths, vec![PathBuf::from(FUSION_VMX_PATH_WITH_SPACES)]);
}

#[test]
fn vmrun_list_output_accepts_uppercase_vmx_extension() {
    let paths = parse_vmrun_list_output(FUSION_VMRUN_LIST_UPPERCASE_EXTENSION_FIXTURE)
        .expect("parse uppercase VMX extension");
    assert_eq!(
        paths,
        vec![PathBuf::from(FUSION_VMX_PATH_UPPERCASE_EXTENSION)]
    );
}

#[test]
fn vmrun_list_output_rejects_count_mismatch() {
    let list = FUSION_VMRUN_LIST_COUNT_MISMATCH_FIXTURE
        .replace(FUSION_VMX_DIRECTORY_PLACEHOLDER, FUSION_FIXTURE_DIRECTORY);
    assert!(matches!(
        parse_vmrun_list_output(&list),
        Err(CollectError::Unreadable(message)) if message == VMRUN_LIST_COUNT_MISMATCH_ERROR
    ));
}

#[test]
fn vmrun_list_output_rejects_non_vmx_path() {
    assert!(matches!(
        parse_vmrun_list_output(FUSION_VMRUN_LIST_NOT_VMX_FIXTURE),
        Err(CollectError::Unreadable(message)) if message == VMRUN_LIST_PATH_ERROR
    ));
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
        parse_smbios_wire_uuid(get_fixture_uuid_bios_raw()),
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
fn vmx_node_prefers_valid_assigned_mac_then_generated_fallback() {
    let vmx_path = Path::new(FUSION_FIXTURE_DIRECTORY).join(FUSION_VMX_FILE_MAC_FALLBACK);
    let node = parse_vmx_node(FUSION_VMX_MAC_FALLBACK, &vmx_path);
    assert_eq!(node.name, FUSION_VM_NAME_MAC_FALLBACK);
    assert_eq!(
        node.identity_keys,
        vec![
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_FIVE.to_owned()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_SIX.to_owned()),
        ]
    );
}

#[test]
fn vmx_node_parses_uppercase_keys_and_escaped_display_name() {
    let vmx_path = Path::new(FUSION_FIXTURE_DIRECTORY).join(FUSION_VMX_FILE_UPPERCASE_ESCAPED);
    let node = parse_vmx_node(FUSION_VMX_UPPERCASE_ESCAPED, &vmx_path);
    assert_eq!(node.name, FUSION_ESCAPED_VM_NAME);
    assert_eq!(
        node.identity_keys,
        vec![
            IdentityKey::SmbiosUuid(parse_expected_uuid()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned()),
        ]
    );
}

#[test]
fn vmx_node_keeps_invalid_display_name_escapes_literal() {
    let vmx_path = Path::new(FUSION_FIXTURE_DIRECTORY).join(FUSION_VMX_FILE_LITERAL_ESCAPES);
    let node = parse_vmx_node(FUSION_VMX_LITERAL_ESCAPES, &vmx_path);
    assert_eq!(node.name, FUSION_LITERAL_VM_NAME);
    assert_eq!(
        node.identity_keys,
        vec![IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned())]
    );
}

#[test]
fn vmx_node_falls_back_to_undecoded_display_name_for_non_utf8_escapes() {
    let vmx_path = Path::new(FUSION_FIXTURE_DIRECTORY).join(FUSION_VMX_FILE_INVALID_UTF8_ESCAPE);
    let node = parse_vmx_node(FUSION_VMX_INVALID_UTF8_ESCAPE, &vmx_path);
    assert_eq!(node.name, FUSION_INVALID_UTF8_VM_NAME);
    assert!(node.identity_keys.is_empty());
}

#[test]
fn vmx_node_parses_crlf_file() {
    let vmx_path = Path::new(FUSION_FIXTURE_DIRECTORY).join(FUSION_VMX_FILE_CRLF);
    let node = parse_vmx_node(FUSION_VMX_CRLF, &vmx_path);
    assert_eq!(node.name, FUSION_VM_NAME_CRLF);
    assert_eq!(
        node.identity_keys,
        vec![
            IdentityKey::SmbiosUuid(parse_expected_uuid()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned()),
        ]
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

#[test]
fn collector_rejects_duplicate_vm_names_as_unreadable() {
    let temp_directory = tempfile::tempdir().expect("temp directory");
    let list = build_duplicate_name_list(temp_directory.path());
    let collector = build_fusion_collector(Ok(list));
    assert!(matches!(
        collector.collect_nodes(),
        Err(CollectError::Unreadable(message))
            if message.starts_with(VMRUN_DUPLICATE_VM_ERROR_PREFIX)
    ));
}

#[test]
fn snapshot_builder_retains_last_good_children_after_duplicate_names() {
    let temp_directory = tempfile::tempdir().expect("temp directory");
    let duplicate_list = build_duplicate_name_list(temp_directory.path());
    let runner = Arc::new(SequenceVmrunRunner::new(vec![
        Ok(build_vmrun_list_fixture()),
        Ok(duplicate_list),
    ]));
    let collector =
        FusionCollector::with_runner(PathBuf::from(VMRUN_COMMAND), Arc::clone(&runner) as _);
    let mut builder = SnapshotBuilder::new(
        Box::new(build_test_self_node()),
        false,
        vec![Box::new(collector)],
    );
    let instance_id = Uuid::parse_str(TEST_INSTANCE_ID).expect("instance ID");
    let sent_at = Timestamp(OffsetDateTime::UNIX_EPOCH);
    let first = builder.build_report(instance_id, 1, sent_at);
    assert_eq!(first.children.len(), 2);
    let second = builder.build_report(instance_id, 2, sent_at);
    assert_eq!(second.children, first.children);
}

fn run_test_script(script: &str, timeout: Duration) -> Result<CommandOutput, CommandError> {
    run_bounded_command(
        Path::new(COMMAND_TEST_SHELL_PROGRAM),
        &[COMMAND_TEST_SHELL_COMMAND_FLAG, script],
        timeout,
    )
}

#[test]
fn bounded_command_returns_stdout() {
    let runner = SystemVmrunRunner;
    let output = runner
        .run_command(
            Path::new(COMMAND_TEST_SHELL_PROGRAM),
            &[COMMAND_TEST_SHELL_COMMAND_FLAG, COMMAND_TEST_SUCCESS_SCRIPT],
        )
        .expect("bounded output");
    assert_eq!(output, COMMAND_TEST_SUCCESS_OUTPUT);
}

#[test]
fn bounded_command_times_out_promptly_with_open_pipe() {
    let timeout = Duration::from_millis(COMMAND_TEST_TIMEOUT_MILLISECONDS);
    let started = Instant::now();
    let error = run_test_script(COMMAND_TEST_HUNG_SCRIPT, timeout).expect_err("timeout");
    let elapsed = started.elapsed();
    assert!(
        matches!(
            &error,
            CommandError::Timeout {
                program,
                timeout: error_timeout,
            } if program == COMMAND_TEST_SHELL_PROGRAM && *error_timeout == timeout
        ),
        "unexpected error: {error:?}"
    );
    assert!(
        elapsed.as_millis() < COMMAND_TEST_PROMPT_RETURN_MILLISECONDS,
        "timed out command returned after {elapsed:?}"
    );
}

#[test]
fn bounded_command_times_out_when_descendant_holds_pipe_after_exit() {
    let timeout = Duration::from_millis(COMMAND_TEST_TIMEOUT_MILLISECONDS);
    let started = Instant::now();
    let error = run_test_script(COMMAND_TEST_DESCENDANT_SCRIPT, timeout).expect_err("timeout");
    let elapsed = started.elapsed();
    assert!(
        matches!(
            &error,
            CommandError::Timeout {
                program,
                timeout: error_timeout,
            } if program == COMMAND_TEST_SHELL_PROGRAM && *error_timeout == timeout
        ),
        "unexpected error: {error:?}"
    );
    assert!(
        elapsed.as_millis() < COMMAND_TEST_PROMPT_RETURN_MILLISECONDS,
        "command with open descendant pipe returned after {elapsed:?}"
    );
}

#[test]
fn bounded_command_rejects_invalid_utf8_stdout() {
    let runner = SystemVmrunRunner;
    let error = runner
        .run_command(
            Path::new(COMMAND_TEST_SHELL_PROGRAM),
            &[
                COMMAND_TEST_SHELL_COMMAND_FLAG,
                COMMAND_TEST_INVALID_UTF8_SCRIPT,
            ],
        )
        .expect_err("invalid UTF-8 stdout");
    assert!(matches!(
        error,
        CollectError::Unreadable(message)
            if message.starts_with(VMRUN_OUTPUT_ENCODING_ERROR_PREFIX)
    ));
}

#[cfg(unix)]
#[test]
fn system_vmrun_runner_reports_nonzero_exit_with_trimmed_stdout() {
    let runner = SystemVmrunRunner;
    match runner.run_command(
        Path::new(COMMAND_TEST_SHELL_PROGRAM),
        &[
            COMMAND_TEST_SHELL_COMMAND_FLAG,
            FUSION_TEST_VMRUN_FAILURE_SCRIPT,
        ],
    ) {
        Err(CollectError::Unavailable(message)) => {
            assert!(message.starts_with(VMRUN_EXIT_ERROR_PREFIX));
            assert!(message.contains(FUSION_TEST_VMRUN_FAILURE_EXIT_CODE));
            assert!(message.ends_with(FUSION_TEST_VMRUN_FAILURE_STDOUT));
        }
        other => panic!("expected unavailable error, got {other:?}"),
    }
}

#[test]
fn system_vmrun_runner_reports_missing_program_as_unavailable() {
    let runner = SystemVmrunRunner;
    let error = runner
        .run_command(Path::new(COMMAND_TEST_MISSING_PROGRAM_PATH), &[])
        .expect_err("missing program");
    assert!(matches!(
        error,
        CollectError::Unavailable(message) if message.starts_with(VMRUN_SPAWN_ERROR_PREFIX)
    ));
}

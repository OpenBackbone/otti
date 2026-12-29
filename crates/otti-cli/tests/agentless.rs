//! Enroll and refresh flows with scripted fake APIs and probes.

mod common;

use std::path::{Path, PathBuf};

use common::constant::*;
use common::fake_api::{FakeApiCall, FakeProxyApi};
use common::fake_probe::{
    FakeCommandResponse, FakeCommandRunner, build_failure_output, build_success_output,
};
use common::{bind_loopback_listener, get_closed_loopback_port};
use otti_api::constant::REPORT_FORMAT;
use otti_api::{
    IdentityKey, JoinRequest, JoinResponse, Report, ReporterId, TokenCreateResponse,
    derive_node_identity,
};
use otti_cli::agentless::{
    AgentlessError, EnrollSummary, RefreshFailure, RefreshReport, RefreshSummary, enroll_device,
    format_enroll_summary, format_refresh_report, refresh_all_devices, refresh_device,
};
use otti_cli::api::ApiError;
use otti_cli::command_runner::CommandError;
use otti_cli::constant::{
    ADB_COMMAND, ADB_CONNECT_COMMAND, ADB_CONNECT_CONNECTED_PREFIX, ADB_GETPROP_COMMAND,
    ADB_SELECT_DEVICE_FLAG, ADB_SHELL_COMMAND, DEFAULT_INVENTORY_TTL_SECONDS, PING_COMMAND,
    PROXY_DIRECTORY_NAME, PROXY_IDENTITY_FILE_SUFFIX, PROXY_REPORT_SEQUENCE,
    PROXY_TOKEN_FILE_SUFFIX, PROXY_TRANSPORT_METADATA_KEY, SSH_COMMAND, TRANSPORT_NAME_ADB,
    TRANSPORT_NAME_PING, TRANSPORT_NAME_SSH, TRANSPORT_NAME_TCP,
};
use otti_cli::inventory::InventoryError;
use otti_cli::probe::{ProbeError, build_ping_probe_command};
use otti_cli::proxy::ProxyState;
use otti_shared::constant::PRIVATE_FILE_MODE;
use otti_test_support::constant::{STATE_DIRECTORY_NAME, TEST_MACHINE_ID};
use otti_test_support::{get_mode, write_file_with_mode};

fn write_inventory(directory: &Path, yaml: &str) -> PathBuf {
    let path = directory.join(TEST_INVENTORY_FILE_NAME);
    std::fs::write(&path, yaml).expect("write inventory");
    path
}

fn write_stored_collect_token(state_dir: &Path, device_name: &str, token: &str) {
    let proxy_directory = state_dir.join(PROXY_DIRECTORY_NAME);
    std::fs::create_dir_all(&proxy_directory).expect("create proxy directory");
    let token_path = proxy_directory.join(format!("{device_name}{PROXY_TOKEN_FILE_SUFFIX}"));
    write_file_with_mode(&token_path, token, PRIVATE_FILE_MODE);
}

fn write_loopback_inventory(directory: &Path, port: u16) -> PathBuf {
    let yaml = INVENTORY_TCP_LOOPBACK_TEMPLATE_YAML
        .replace(INVENTORY_TCP_PORT_PLACEHOLDER, &port.to_string());
    write_inventory(directory, &yaml)
}

fn create_weak_identity(state_dir: &Path, device_name: &str) -> String {
    let state = ProxyState::open(state_dir).expect("open proxy state");
    state
        .load_or_create_weak_identity(device_name)
        .expect("weak identity")
}

fn get_reporter_file_path(state_dir: &Path, device_name: &str) -> PathBuf {
    state_dir
        .join(PROXY_DIRECTORY_NAME)
        .join(format!("{device_name}{PROXY_REPORTER_FILE_SUFFIX}"))
}

fn assert_reporter_identity_changed(error: AgentlessError, expected: &str, got: &str) {
    let expected_message = format!(
        "device {TEST_NODE_PUBLIC_ID:?} reporter identity changed from {expected} to {got}; re-enroll the device"
    );
    assert_eq!(error.to_string(), expected_message);
}

fn build_output_runner(fixtures: &[&str]) -> FakeCommandRunner {
    let responses = fixtures
        .iter()
        .map(|fixture| FakeCommandResponse::Output(build_success_output(fixture)))
        .collect();
    FakeCommandRunner::new(responses)
}

fn write_refresh_fixture(directory: &Path) -> (PathBuf, PathBuf) {
    let inventory_path = write_inventory(directory, INVENTORY_MINIMAL_YAML);
    let state_dir = directory.join(STATE_DIRECTORY_NAME);
    write_stored_collect_token(&state_dir, TEST_NODE_PUBLIC_ID, TEST_COLLECT_TOKEN);
    (inventory_path, state_dir)
}

fn assert_stored_reporter(state_dir: &Path, reporter_id: &str) {
    assert_eq!(
        std::fs::read_to_string(get_reporter_file_path(state_dir, TEST_NODE_PUBLIC_ID))
            .expect("read reporter id"),
        reporter_id
    );
}

fn refresh_test_device(
    inventory_path: &Path,
    state_dir: &Path,
    api: &FakeProxyApi,
    runner: &FakeCommandRunner,
) -> Result<RefreshSummary, AgentlessError> {
    refresh_device(inventory_path, TEST_NODE_PUBLIC_ID, state_dir, api, runner)
}

fn build_join_token_response() -> TokenCreateResponse {
    serde_json::from_str(JOIN_TOKEN_RESPONSE_JSON).expect("join token fixture")
}

fn build_join_response(reporter_id: &str) -> JoinResponse {
    JoinResponse {
        token: TEST_COLLECT_TOKEN.to_owned(),
        reporter_id: ReporterId(reporter_id.to_owned()),
    }
}

fn build_fake_api(join_response: JoinResponse) -> FakeProxyApi {
    FakeProxyApi::new(build_join_token_response(), join_response)
}

fn assert_reachability_report(report: &Report, mac_address: &str, transport_name: &str) {
    assert_eq!(report.ttl_seconds, Some(TEST_NETWORK_FABRIC_TTL_SECONDS));
    assert!(report.identity_weak);
    assert_eq!(
        report.subject.identity_keys,
        vec![IdentityKey::MacAddress(mac_address.to_owned())]
    );
    assert_eq!(
        report.subject.metadata.get(PROXY_TRANSPORT_METADATA_KEY),
        Some(&serde_json::Value::String(transport_name.to_owned()))
    );
}

#[test]
fn enroll_device_joins_stores_token_and_pushes_first_report() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_VALID_YAML);
    let expected_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let api = build_fake_api(build_join_response(&expected_reporter));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        SSH_PROBE_OUTPUT_FIXTURE,
    ))]);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let summary = enroll_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect("enroll device");
    assert_eq!(summary.name, TEST_NODE_PUBLIC_ID);
    assert_eq!(summary.reporter_id, expected_reporter);
    assert!(!summary.identity_weak);
    let expected_token_path = state_dir
        .join(PROXY_DIRECTORY_NAME)
        .join(format!("{}{PROXY_TOKEN_FILE_SUFFIX}", TEST_NODE_PUBLIC_ID));
    assert_eq!(summary.token_path, expected_token_path);
    assert_eq!(
        std::fs::read_to_string(&expected_token_path).expect("read collect token"),
        TEST_COLLECT_TOKEN
    );
    assert_eq!(get_mode(&expected_token_path), PRIVATE_FILE_MODE);
    assert_eq!(runner.get_commands().len(), 1);
    assert_eq!(runner.get_commands()[0].program, SSH_COMMAND);

    let calls = api.get_calls();
    assert_eq!(calls.len(), 3);
    match &calls[0] {
        FakeApiCall::CreateJoinToken { admin_token, .. } => {
            assert_eq!(admin_token, TEST_ADMIN_TOKEN);
        }
        other => panic!("expected create join token, got {other:?}"),
    }
    let join_token_response = build_join_token_response();
    match &calls[1] {
        FakeApiCall::ExchangeJoinToken {
            join_token,
            request,
        } => {
            assert_eq!(join_token, &join_token_response.token);
            assert_eq!(
                request,
                &JoinRequest {
                    identity_hash: expected_reporter.clone(),
                }
            );
        }
        other => panic!("expected join exchange, got {other:?}"),
    }
    let report_calls = api.get_report_calls();
    assert_eq!(report_calls.len(), 1);
    let (collect_token, report) = &report_calls[0];
    assert_eq!(collect_token, TEST_COLLECT_TOKEN);
    assert_eq!(report.format, REPORT_FORMAT);
    assert_eq!(report.sequence, PROXY_REPORT_SEQUENCE);
    assert_eq!(report.ttl_seconds, Some(TEST_INVENTORY_TTL_SECONDS));
    assert!(!report.identity_weak);
    assert_eq!(report.subject.name, TEST_NODE_PUBLIC_ID);
    assert_eq!(
        report.subject.metadata.get(PROXY_TRANSPORT_METADATA_KEY),
        Some(&serde_json::Value::String(TRANSPORT_NAME_SSH.to_owned()))
    );
}

#[test]
fn enroll_adb_device_uses_strong_serial_identity() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_VALID_YAML);
    let expected_reporter =
        derive_node_identity(TEST_ADB_SERIAL.as_bytes()).expect("derived reporter ID");
    let api = build_fake_api(build_join_response(&expected_reporter));
    let connect_output = format!("{ADB_CONNECT_CONNECTED_PREFIX}{TEST_ADB_EXPLICIT_TARGET}");
    let runner = FakeCommandRunner::new(vec![
        FakeCommandResponse::Output(build_success_output(&connect_output)),
        FakeCommandResponse::Output(build_success_output(ADB_GETPROP_FIXTURE)),
    ]);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let summary = enroll_device(
        &inventory_path,
        TEST_ADB_DEVICE_NAME,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect("enroll ADB device");
    assert_eq!(summary.reporter_id, expected_reporter);
    assert!(!summary.identity_weak);
    let commands = runner.get_commands();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].program, ADB_COMMAND);
    assert_eq!(
        commands[0].arguments,
        vec![
            ADB_CONNECT_COMMAND.to_owned(),
            TEST_ADB_EXPLICIT_TARGET.to_owned(),
        ]
    );
    assert_eq!(commands[1].program, ADB_COMMAND);
    assert_eq!(
        commands[1].arguments,
        vec![
            ADB_SELECT_DEVICE_FLAG.to_owned(),
            TEST_ADB_EXPLICIT_TARGET.to_owned(),
            ADB_SHELL_COMMAND.to_owned(),
            ADB_GETPROP_COMMAND.to_owned(),
        ]
    );
    let report_calls = api.get_report_calls();
    assert_eq!(report_calls.len(), 1);
    let report = &report_calls[0].1;
    assert_eq!(report.ttl_seconds, Some(DEFAULT_INVENTORY_TTL_SECONDS));
    assert_eq!(
        report.subject.metadata.get(PROXY_TRANSPORT_METADATA_KEY),
        Some(&serde_json::Value::String(TRANSPORT_NAME_ADB.to_owned()))
    );
}

#[test]
fn enroll_device_with_no_strong_source_persists_weak_identity() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_VALID_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let weak_reporter = create_weak_identity(&state_dir, TEST_NODE_PUBLIC_ID);
    let api = build_fake_api(build_join_response(&weak_reporter));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        SSH_PROBE_OUTPUT_PLACEHOLDERS_FIXTURE,
    ))]);
    let summary = enroll_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect("enroll weak device");
    assert!(summary.identity_weak);
    assert_eq!(summary.reporter_id, weak_reporter);
    let identity_path = state_dir.join(PROXY_DIRECTORY_NAME).join(format!(
        "{}{PROXY_IDENTITY_FILE_SUFFIX}",
        TEST_NODE_PUBLIC_ID
    ));
    assert_eq!(
        std::fs::read_to_string(identity_path).expect("read weak identity"),
        weak_reporter
    );
}

#[test]
fn enroll_device_rejects_mismatched_reporter_id() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_VALID_YAML);
    let expected_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let other_reporter = derive_node_identity(b"synthetic-other-machine").expect("identity");
    let api = build_fake_api(build_join_response(&other_reporter));
    let runner = build_output_runner(&[SSH_PROBE_OUTPUT_FIXTURE]);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let error = enroll_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect_err("reporter mismatch");
    let AgentlessError::ReporterIdMismatch {
        expected,
        got,
        token_path,
    } = error
    else {
        panic!("expected reporter ID mismatch");
    };
    assert_eq!(expected, expected_reporter);
    assert_eq!(got, other_reporter);
    let expected_token_path = state_dir
        .join(PROXY_DIRECTORY_NAME)
        .join(format!("{}{PROXY_TOKEN_FILE_SUFFIX}", TEST_NODE_PUBLIC_ID));
    assert_eq!(token_path, expected_token_path);
    assert_eq!(
        std::fs::read_to_string(&expected_token_path).expect("read stored server token"),
        TEST_COLLECT_TOKEN
    );
    assert_eq!(get_mode(&expected_token_path), PRIVATE_FILE_MODE);
    assert!(api.get_report_calls().is_empty());
}

#[test]
fn enroll_device_rejects_invalid_server_reporter_id() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_VALID_YAML);
    let api = build_fake_api(build_join_response(INVALID_REPORTER_ID));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        SSH_PROBE_OUTPUT_FIXTURE,
    ))]);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let error = enroll_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect_err("invalid server reporter id");
    assert!(matches!(error, AgentlessError::State(_)));
    assert!(
        error.to_string().contains("reporter identity file"),
        "unexpected error: {error}"
    );
    assert!(!get_reporter_file_path(&state_dir, TEST_NODE_PUBLIC_ID).exists());
}

#[test]
fn refresh_device_rejects_invalid_recorded_reporter_file() {
    for contents in [INVALID_REPORTER_ID.as_bytes(), INVALID_UTF8_REPORTER_ID] {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let (inventory_path, state_dir) = write_refresh_fixture(temp_dir.path());
        write_file_with_mode(
            &get_reporter_file_path(&state_dir, TEST_NODE_PUBLIC_ID),
            contents,
            PRIVATE_FILE_MODE,
        );
        let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
        let runner = FakeCommandRunner::new(vec![]);
        let error = refresh_test_device(&inventory_path, &state_dir, &api, &runner)
            .expect_err("invalid reporter file");
        assert!(matches!(error, AgentlessError::State(_)));
        assert!(
            error.to_string().contains("reporter identity file"),
            "unexpected error: {error}"
        );
        assert!(api.get_calls().is_empty());
        assert!(runner.get_commands().is_empty());
    }
}

#[test]
fn enroll_device_rejects_device_with_otti_agent_installed() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_MINIMAL_YAML);
    let expected_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let api = build_fake_api(build_join_response(&expected_reporter));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        SSH_PROBE_OUTPUT_OTTI_AGENT_FIXTURE,
    ))]);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let error = enroll_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect_err("agent installed");
    assert!(matches!(
        error,
        AgentlessError::AgentInstalled { name } if name == TEST_NODE_PUBLIC_ID
    ));
    assert!(api.get_calls().is_empty());
    let token_path = state_dir
        .join(PROXY_DIRECTORY_NAME)
        .join(format!("{}{PROXY_TOKEN_FILE_SUFFIX}", TEST_NODE_PUBLIC_ID));
    assert!(!token_path.exists());
}

#[test]
fn enroll_unknown_device_name_is_rejected() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_MINIMAL_YAML);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = FakeCommandRunner::new(Vec::new());
    let error = enroll_device(
        &inventory_path,
        TEST_ADB_DEVICE_NAME,
        TEST_ADMIN_TOKEN,
        temp_dir.path(),
        &api,
        &runner,
    )
    .expect_err("unknown device");
    assert!(matches!(error, AgentlessError::DeviceNotFound { .. }));
    assert!(api.get_calls().is_empty());
    assert!(runner.get_commands().is_empty());
}

#[test]
fn failed_weak_refresh_does_not_persist_identity_before_strong_retry() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let (inventory_path, state_dir) = write_refresh_fixture(temp_dir.path());
    let expected_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let failing_api = build_fake_api(build_join_response(&expected_reporter))
        .with_put_report_error(ApiError::Connection(TEST_REPORT_FAILURE_MESSAGE.to_owned()));
    let runner = build_output_runner(&[SSH_PROBE_OUTPUT_PLACEHOLDERS_FIXTURE]);
    let error = refresh_test_device(&inventory_path, &state_dir, &failing_api, &runner)
        .expect_err("report upload failure");
    assert!(matches!(error, AgentlessError::Api(_)));
    let reporter_path = get_reporter_file_path(&state_dir, TEST_NODE_PUBLIC_ID);
    let identity_path = state_dir.join(PROXY_DIRECTORY_NAME).join(format!(
        "{}{PROXY_IDENTITY_FILE_SUFFIX}",
        TEST_NODE_PUBLIC_ID
    ));
    assert!(!reporter_path.exists());
    assert!(!identity_path.exists());
    let succeeding_api = build_fake_api(build_join_response(&expected_reporter));
    let runner = build_output_runner(&[SSH_PROBE_OUTPUT_FIXTURE]);
    let summary = refresh_test_device(&inventory_path, &state_dir, &succeeding_api, &runner)
        .expect("subsequent refresh");
    assert_eq!(summary.reporter_id, expected_reporter);
    assert_stored_reporter(&state_dir, &expected_reporter);
    assert!(!identity_path.exists());
}

#[test]
fn refresh_device_persists_new_weak_identity_after_report_succeeds() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let (inventory_path, state_dir) = write_refresh_fixture(temp_dir.path());
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = build_output_runner(&[SSH_PROBE_OUTPUT_PLACEHOLDERS_FIXTURE]);
    let summary = refresh_test_device(&inventory_path, &state_dir, &api, &runner)
        .expect("refresh weak device");
    assert!(summary.identity_weak);
    let identity_path = state_dir.join(PROXY_DIRECTORY_NAME).join(format!(
        "{}{PROXY_IDENTITY_FILE_SUFFIX}",
        TEST_NODE_PUBLIC_ID
    ));
    assert_eq!(
        std::fs::read_to_string(identity_path).expect("read weak identity"),
        summary.reporter_id
    );
    assert_stored_reporter(&state_dir, &summary.reporter_id);
}

#[test]
fn refresh_device_uses_stored_collect_token_without_admin_token() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_MINIMAL_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    write_stored_collect_token(&state_dir, TEST_NODE_PUBLIC_ID, TEST_COLLECT_TOKEN);
    let expected_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let api = build_fake_api(build_join_response(&expected_reporter));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        SSH_PROBE_OUTPUT_FIXTURE,
    ))]);
    let summary = refresh_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        &state_dir,
        &api,
        &runner,
    )
    .expect("refresh device");
    assert_eq!(summary.name, TEST_NODE_PUBLIC_ID);
    assert_eq!(summary.reporter_id, expected_reporter);
    assert!(!summary.identity_weak);
    let calls = api.get_calls();
    assert_eq!(calls.len(), 1);
    assert!(matches!(calls[0], FakeApiCall::PutReport { .. }));
    let report_calls = api.get_report_calls();
    assert_eq!(report_calls[0].0, TEST_COLLECT_TOKEN);
    assert_eq!(
        report_calls[0].1.ttl_seconds,
        Some(DEFAULT_INVENTORY_TTL_SECONDS)
    );
}

#[test]
fn refresh_device_rejects_reporter_identity_drift() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_VALID_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let weak_reporter = create_weak_identity(&state_dir, TEST_NODE_PUBLIC_ID);
    let strong_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let api = build_fake_api(build_join_response(&weak_reporter));
    let runner = build_output_runner(&[
        SSH_PROBE_OUTPUT_PLACEHOLDERS_FIXTURE,
        SSH_PROBE_OUTPUT_FIXTURE,
    ]);
    let summary = enroll_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect("enroll weak device");
    assert_eq!(summary.reporter_id, weak_reporter);
    assert_stored_reporter(&state_dir, &weak_reporter);

    let error = refresh_test_device(&inventory_path, &state_dir, &api, &runner)
        .expect_err("identity drift");
    assert_reporter_identity_changed(error, &weak_reporter, &strong_reporter);
    assert_eq!(api.get_report_calls().len(), 1);
    assert_stored_reporter(&state_dir, &weak_reporter);
}

#[test]
fn refresh_device_rejects_identity_drift_without_recorded_reporter() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let (inventory_path, state_dir) = write_refresh_fixture(temp_dir.path());
    let weak_reporter = create_weak_identity(&state_dir, TEST_NODE_PUBLIC_ID);
    let strong_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let api = build_fake_api(build_join_response(&weak_reporter));
    let runner = build_output_runner(&[SSH_PROBE_OUTPUT_FIXTURE]);
    let error = refresh_test_device(&inventory_path, &state_dir, &api, &runner)
        .expect_err("legacy weak identity drift");
    assert_reporter_identity_changed(error, &weak_reporter, &strong_reporter);
    assert!(api.get_calls().is_empty());
}

#[test]
fn refresh_device_rejects_strong_reporter_identity_drift() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_VALID_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let enrolled_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let drifted_reporter =
        derive_node_identity(DRIFTED_MACHINE_ID.as_bytes()).expect("drifted reporter ID");
    let api = build_fake_api(build_join_response(&enrolled_reporter));
    let runner = build_output_runner(&[SSH_PROBE_OUTPUT_FIXTURE, SSH_PROBE_OUTPUT_DRIFTED_FIXTURE]);
    let summary = enroll_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect("enroll strong device");
    assert_eq!(summary.reporter_id, enrolled_reporter);
    let error = refresh_test_device(&inventory_path, &state_dir, &api, &runner)
        .expect_err("strong identity drift");
    assert_reporter_identity_changed(error, &enrolled_reporter, &drifted_reporter);
    assert_eq!(api.get_report_calls().len(), 1);
}

#[test]
fn refresh_device_accepts_legacy_weak_enrollment_and_records_reporter() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let (inventory_path, state_dir) = write_refresh_fixture(temp_dir.path());
    let weak_reporter = create_weak_identity(&state_dir, TEST_NODE_PUBLIC_ID);
    let api = build_fake_api(build_join_response(&weak_reporter));
    let runner = build_output_runner(&[SSH_PROBE_OUTPUT_PLACEHOLDERS_FIXTURE]);
    let summary = refresh_test_device(&inventory_path, &state_dir, &api, &runner)
        .expect("refresh legacy weak device");
    assert_eq!(summary.reporter_id, weak_reporter);
    assert!(summary.identity_weak);
    assert_stored_reporter(&state_dir, &weak_reporter);
}

#[test]
fn refresh_device_rejects_device_with_otti_agent_installed() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_MINIMAL_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    write_stored_collect_token(&state_dir, TEST_NODE_PUBLIC_ID, TEST_COLLECT_TOKEN);
    let expected_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let api = build_fake_api(build_join_response(&expected_reporter));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        SSH_PROBE_OUTPUT_OTTI_AGENT_FIXTURE,
    ))]);
    let error = refresh_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        &state_dir,
        &api,
        &runner,
    )
    .expect_err("agent installed");
    assert!(matches!(
        error,
        AgentlessError::AgentInstalled { name } if name == TEST_NODE_PUBLIC_ID
    ));
    assert!(api.get_calls().is_empty());
    let token_path = state_dir
        .join(PROXY_DIRECTORY_NAME)
        .join(format!("{}{PROXY_TOKEN_FILE_SUFFIX}", TEST_NODE_PUBLIC_ID));
    assert_eq!(
        std::fs::read_to_string(&token_path).expect("read token"),
        TEST_COLLECT_TOKEN
    );
}

#[test]
fn refresh_device_without_stored_token_probes_nothing() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_MINIMAL_YAML);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = FakeCommandRunner::new(Vec::new());
    let error = refresh_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        temp_dir.path(),
        &api,
        &runner,
    )
    .expect_err("missing collect token");
    assert!(matches!(error, AgentlessError::MissingCollectToken { .. }));
    assert!(runner.get_commands().is_empty());
    assert!(api.get_calls().is_empty());
}

#[test]
fn failed_probe_leaves_previous_report_untouched() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_MINIMAL_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    write_stored_collect_token(&state_dir, TEST_NODE_PUBLIC_ID, TEST_COLLECT_TOKEN);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Failure(CommandError::Failed {
        program: SSH_COMMAND.to_owned(),
        message: TEST_PROBE_FAILURE_MESSAGE.to_owned(),
    })]);
    let error = refresh_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        &state_dir,
        &api,
        &runner,
    )
    .expect_err("probe failure");
    assert!(matches!(error, AgentlessError::Probe(_)));
    assert!(api.get_report_calls().is_empty());
    let token_path = state_dir
        .join(PROXY_DIRECTORY_NAME)
        .join(format!("{}{PROXY_TOKEN_FILE_SUFFIX}", TEST_NODE_PUBLIC_ID));
    assert_eq!(
        std::fs::read_to_string(&token_path).expect("read token"),
        TEST_COLLECT_TOKEN
    );
}

#[test]
fn refresh_all_devices_collects_failures() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_VALID_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    write_stored_collect_token(&state_dir, TEST_NODE_PUBLIC_ID, TEST_COLLECT_TOKEN);
    write_stored_collect_token(&state_dir, TEST_ADB_DEVICE_NAME, TEST_COLLECT_TOKEN);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = FakeCommandRunner::new(vec![
        FakeCommandResponse::Output(build_success_output(SSH_PROBE_OUTPUT_FIXTURE)),
        FakeCommandResponse::Failure(CommandError::Failed {
            program: ADB_COMMAND.to_owned(),
            message: TEST_PROBE_FAILURE_MESSAGE.to_owned(),
        }),
    ]);
    let report = refresh_all_devices(&inventory_path, &state_dir, &api, &runner)
        .expect("refresh all devices");
    assert_eq!(report.refreshed.len(), 1);
    assert_eq!(report.refreshed[0].name, TEST_NODE_PUBLIC_ID);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].name, TEST_ADB_DEVICE_NAME);
    assert!(!report.failed[0].message.is_empty());
    assert_eq!(api.get_report_calls().len(), 1);
}

#[test]
fn refresh_all_devices_reports_every_device() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_VALID_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    write_stored_collect_token(&state_dir, TEST_NODE_PUBLIC_ID, TEST_COLLECT_TOKEN);
    write_stored_collect_token(&state_dir, TEST_ADB_DEVICE_NAME, TEST_COLLECT_TOKEN);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let connect_output = format!("{ADB_CONNECT_CONNECTED_PREFIX}{TEST_ADB_EXPLICIT_TARGET}");
    let runner = FakeCommandRunner::new(vec![
        FakeCommandResponse::Output(build_success_output(SSH_PROBE_OUTPUT_FIXTURE)),
        FakeCommandResponse::Output(build_success_output(&connect_output)),
        FakeCommandResponse::Output(build_success_output(ADB_GETPROP_FIXTURE)),
    ]);
    let report = refresh_all_devices(&inventory_path, &state_dir, &api, &runner)
        .expect("refresh all devices");
    assert_eq!(report.refreshed.len(), 2);
    assert!(report.failed.is_empty());
    assert_eq!(api.get_report_calls().len(), 2);
}

#[test]
fn proxy_state_weak_identity_file_is_under_device_name() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let state = ProxyState::open(&state_dir).expect("open proxy state");
    let identity = state
        .load_or_create_weak_identity(TEST_NODE_PUBLIC_ID)
        .expect("weak identity");
    let path = state
        .get_proxy_directory()
        .join(format!("{TEST_NODE_PUBLIC_ID}{PROXY_IDENTITY_FILE_SUFFIX}"));
    assert_eq!(
        std::fs::read_to_string(path).expect("read identity"),
        identity
    );
}

#[test]
fn format_enroll_summary_json_prints_fields() {
    let summary = EnrollSummary {
        name: TEST_NODE_PUBLIC_ID.to_owned(),
        reporter_id: TEST_MACHINE_ID.to_owned(),
        identity_weak: false,
        token_path: PathBuf::from(TEST_INVENTORY_FILE_NAME),
    };
    let json_output = format_enroll_summary(&summary, true).expect("json summary");
    let value: serde_json::Value = serde_json::from_str(&json_output).expect("JSON summary");
    assert_eq!(
        value.get("name"),
        Some(&serde_json::Value::String(TEST_NODE_PUBLIC_ID.to_owned()))
    );
    assert!(json_output.ends_with('\n'));
    let human_output = format_enroll_summary(&summary, false).expect("human summary");
    assert!(human_output.contains(TEST_NODE_PUBLIC_ID));
}

#[test]
fn format_refresh_report_json_prints_refreshed_and_failed() {
    let report = RefreshReport {
        refreshed: vec![RefreshSummary {
            name: TEST_NODE_PUBLIC_ID.to_owned(),
            reporter_id: TEST_MACHINE_ID.to_owned(),
            identity_weak: false,
        }],
        failed: vec![RefreshFailure {
            name: TEST_ADB_DEVICE_NAME.to_owned(),
            message: TEST_PROBE_FAILURE_MESSAGE.to_owned(),
        }],
    };
    let json_output = format_refresh_report(&report, true).expect("json report");
    let value: serde_json::Value = serde_json::from_str(&json_output).expect("JSON report");
    assert!(value.get("refreshed").is_some());
    assert!(value.get("failed").is_some());
    assert!(json_output.ends_with('\n'));
    let human_output = format_refresh_report(&report, false).expect("human report");
    assert!(human_output.contains(TEST_ADB_DEVICE_NAME));
}

#[test]
fn enroll_invalid_device_name_fails_before_probe_or_api() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_INVALID_DEVICE_NAME_YAML);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = FakeCommandRunner::new(Vec::new());
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let error = enroll_device(
        &inventory_path,
        TEST_INVALID_DEVICE_NAME,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect_err("invalid device name");
    assert!(matches!(
        error,
        AgentlessError::Inventory(InventoryError::InvalidDeviceName { name })
            if name == TEST_INVALID_DEVICE_NAME
    ));
    assert!(api.get_calls().is_empty());
    assert!(runner.get_commands().is_empty());
}

#[test]
fn enroll_and_refresh_ping_device_reports_mac_hint_with_weak_identity() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_REACHABILITY_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let weak_reporter = create_weak_identity(&state_dir, TEST_PING_DEVICE_NAME);
    let api = build_fake_api(build_join_response(&weak_reporter));
    let success_output = build_success_output("");
    let runner = FakeCommandRunner::new(vec![
        FakeCommandResponse::Output(success_output.clone()),
        FakeCommandResponse::Output(success_output),
    ]);
    let summary = enroll_device(
        &inventory_path,
        TEST_PING_DEVICE_NAME,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect("enroll ping device");
    assert_eq!(summary.name, TEST_PING_DEVICE_NAME);
    assert_eq!(summary.reporter_id, weak_reporter);
    assert!(summary.identity_weak);
    let state = ProxyState::open(&state_dir).expect("open proxy state");
    assert_eq!(
        state
            .load_collect_token(TEST_PING_DEVICE_NAME)
            .expect("load collect token")
            .as_deref(),
        Some(TEST_COLLECT_TOKEN)
    );
    let commands = runner.get_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(
        commands[0],
        build_ping_probe_command(TEST_PING_IPV4_ADDRESS).expect("ping command")
    );
    let report_calls = api.get_report_calls();
    assert_eq!(report_calls.len(), 1);
    let enroll_report = &report_calls[0].1;
    assert_reachability_report(enroll_report, TEST_PING_MAC_ADDRESS, TRANSPORT_NAME_PING);

    let refreshed = refresh_device(
        &inventory_path,
        TEST_PING_DEVICE_NAME,
        &state_dir,
        &api,
        &runner,
    )
    .expect("refresh ping device");
    assert_eq!(refreshed.name, TEST_PING_DEVICE_NAME);
    assert_eq!(refreshed.reporter_id, weak_reporter);
    assert!(refreshed.identity_weak);
    assert_eq!(runner.get_commands().len(), 2);
    let report_calls = api.get_report_calls();
    assert_eq!(report_calls.len(), 2);
    let refresh_report = &report_calls[1].1;
    assert_reachability_report(refresh_report, TEST_PING_MAC_ADDRESS, TRANSPORT_NAME_PING);
}

#[test]
fn enroll_and_refresh_tcp_device_reports_tcp_transport_metadata() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let (listener, port) = bind_loopback_listener();
    let inventory_path = write_loopback_inventory(temp_dir.path(), port);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let weak_reporter = create_weak_identity(&state_dir, TEST_TCP_DEVICE_NAME);
    let api = build_fake_api(build_join_response(&weak_reporter));
    let runner = FakeCommandRunner::new(Vec::new());
    let summary = enroll_device(
        &inventory_path,
        TEST_TCP_DEVICE_NAME,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect("enroll TCP device");
    assert_eq!(summary.name, TEST_TCP_DEVICE_NAME);
    assert_eq!(summary.reporter_id, weak_reporter);
    assert!(summary.identity_weak);
    assert!(runner.get_commands().is_empty());
    let report_calls = api.get_report_calls();
    assert_eq!(report_calls.len(), 1);
    let enroll_report = &report_calls[0].1;
    assert_reachability_report(enroll_report, TEST_TCP_MAC_ADDRESS, TRANSPORT_NAME_TCP);

    let refreshed = refresh_device(
        &inventory_path,
        TEST_TCP_DEVICE_NAME,
        &state_dir,
        &api,
        &runner,
    )
    .expect("refresh TCP device");
    assert_eq!(refreshed.reporter_id, weak_reporter);
    assert!(refreshed.identity_weak);
    assert!(runner.get_commands().is_empty());
    let report_calls = api.get_report_calls();
    assert_eq!(report_calls.len(), 2);
    let refresh_report = &report_calls[1].1;
    assert_reachability_report(refresh_report, TEST_TCP_MAC_ADDRESS, TRANSPORT_NAME_TCP);
    drop(listener);
}

#[test]
fn declared_mac_hint_merges_with_ssh_probe_mac_addresses() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_SSH_MAC_HINT_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let expected_reporter =
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).expect("derived reporter ID");
    let api = build_fake_api(build_join_response(&expected_reporter));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        SSH_PROBE_OUTPUT_FIXTURE,
    ))]);
    let summary = enroll_device(
        &inventory_path,
        TEST_NODE_PUBLIC_ID,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect("enroll SSH device with MAC hint");
    assert_eq!(summary.reporter_id, expected_reporter);
    assert!(!summary.identity_weak);
    let report_calls = api.get_report_calls();
    assert_eq!(report_calls.len(), 1);
    assert_eq!(
        report_calls[0].1.subject.identity_keys,
        vec![
            IdentityKey::SmbiosUuid(TEST_PRODUCT_UUID.parse().expect("synthetic UUID")),
            IdentityKey::Serial(TEST_PRODUCT_SERIAL.to_owned()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned()),
            IdentityKey::MacAddress(TEST_MAC_ADDRESS_TWO.to_owned()),
            IdentityKey::MacAddress(TEST_SSH_HINT_MAC_ADDRESS.to_owned()),
        ]
    );
}

#[test]
fn failed_ping_enroll_stores_no_token_and_calls_no_api() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_REACHABILITY_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_failure_output(
        TEST_PROBE_FAILURE_MESSAGE,
    ))]);
    let error = enroll_device(
        &inventory_path,
        TEST_PING_DEVICE_NAME,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect_err("failed ping enroll");
    assert!(matches!(
        error,
        AgentlessError::Probe(ProbeError::Command(CommandError::Failed { program, .. }))
            if program == PING_COMMAND
    ));
    assert!(api.get_calls().is_empty());
    let token_path = ProxyState::open(&state_dir)
        .expect("open proxy state")
        .get_token_path(TEST_PING_DEVICE_NAME);
    assert!(!token_path.exists());
}

#[test]
fn failed_tcp_enroll_stores_no_token_and_calls_no_api() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let port = get_closed_loopback_port();
    let inventory_path = write_loopback_inventory(temp_dir.path(), port);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = FakeCommandRunner::new(Vec::new());
    let error = enroll_device(
        &inventory_path,
        TEST_TCP_DEVICE_NAME,
        TEST_ADMIN_TOKEN,
        &state_dir,
        &api,
        &runner,
    )
    .expect_err("failed TCP enroll");
    assert!(matches!(
        error,
        AgentlessError::Probe(ProbeError::TcpConnectFailed { port: failed_port, .. })
            if failed_port == port
    ));
    assert!(api.get_calls().is_empty());
    let token_path = ProxyState::open(&state_dir)
        .expect("open proxy state")
        .get_token_path(TEST_TCP_DEVICE_NAME);
    assert!(!token_path.exists());
}

#[test]
fn failed_ping_refresh_keeps_token_and_sends_no_report() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let inventory_path = write_inventory(temp_dir.path(), INVENTORY_REACHABILITY_YAML);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    write_stored_collect_token(&state_dir, TEST_PING_DEVICE_NAME, TEST_COLLECT_TOKEN);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_failure_output(
        TEST_PROBE_FAILURE_MESSAGE,
    ))]);
    let error = refresh_device(
        &inventory_path,
        TEST_PING_DEVICE_NAME,
        &state_dir,
        &api,
        &runner,
    )
    .expect_err("failed ping refresh");
    assert!(matches!(
        error,
        AgentlessError::Probe(ProbeError::Command(CommandError::Failed { program, .. }))
            if program == PING_COMMAND
    ));
    assert!(api.get_calls().is_empty());
    let state = ProxyState::open(&state_dir).expect("open proxy state");
    assert_eq!(
        state
            .load_collect_token(TEST_PING_DEVICE_NAME)
            .expect("load collect token")
            .as_deref(),
        Some(TEST_COLLECT_TOKEN)
    );
}

#[test]
fn failed_tcp_refresh_keeps_token_and_sends_no_report() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let port = get_closed_loopback_port();
    let inventory_path = write_loopback_inventory(temp_dir.path(), port);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    write_stored_collect_token(&state_dir, TEST_TCP_DEVICE_NAME, TEST_COLLECT_TOKEN);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = FakeCommandRunner::new(Vec::new());
    let error = refresh_device(
        &inventory_path,
        TEST_TCP_DEVICE_NAME,
        &state_dir,
        &api,
        &runner,
    )
    .expect_err("failed TCP refresh");
    assert!(matches!(
        error,
        AgentlessError::Probe(ProbeError::TcpConnectFailed { port: failed_port, .. })
            if failed_port == port
    ));
    assert!(api.get_calls().is_empty());
    let state = ProxyState::open(&state_dir).expect("open proxy state");
    assert_eq!(
        state
            .load_collect_token(TEST_TCP_DEVICE_NAME)
            .expect("load collect token")
            .as_deref(),
        Some(TEST_COLLECT_TOKEN)
    );
}

#[test]
fn refresh_all_isolates_failed_ping_and_refreshes_tcp() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let (listener, port) = bind_loopback_listener();
    let inventory_path = write_loopback_inventory(temp_dir.path(), port);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    write_stored_collect_token(&state_dir, TEST_PING_DEVICE_NAME, TEST_COLLECT_TOKEN);
    write_stored_collect_token(&state_dir, TEST_TCP_DEVICE_NAME, TEST_COLLECT_TOKEN);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_failure_output(
        TEST_PROBE_FAILURE_MESSAGE,
    ))]);
    let report = refresh_all_devices(&inventory_path, &state_dir, &api, &runner)
        .expect("refresh all with failed ping");
    assert_eq!(report.refreshed.len(), 1);
    assert_eq!(report.refreshed[0].name, TEST_TCP_DEVICE_NAME);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].name, TEST_PING_DEVICE_NAME);
    assert!(!report.failed[0].message.is_empty());
    let report_calls = api.get_report_calls();
    assert_eq!(report_calls.len(), 1);
    assert_reachability_report(&report_calls[0].1, TEST_TCP_MAC_ADDRESS, TRANSPORT_NAME_TCP);
    drop(listener);
}

#[test]
fn refresh_all_isolates_failed_tcp_and_refreshes_ping() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let port = get_closed_loopback_port();
    let inventory_path = write_loopback_inventory(temp_dir.path(), port);
    let state_dir = temp_dir.path().join(STATE_DIRECTORY_NAME);
    write_stored_collect_token(&state_dir, TEST_PING_DEVICE_NAME, TEST_COLLECT_TOKEN);
    write_stored_collect_token(&state_dir, TEST_TCP_DEVICE_NAME, TEST_COLLECT_TOKEN);
    let api = build_fake_api(build_join_response(TEST_MACHINE_ID));
    let runner =
        FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(""))]);
    let report = refresh_all_devices(&inventory_path, &state_dir, &api, &runner)
        .expect("refresh all with failed TCP");
    assert_eq!(report.refreshed.len(), 1);
    assert_eq!(report.refreshed[0].name, TEST_PING_DEVICE_NAME);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].name, TEST_TCP_DEVICE_NAME);
    assert!(!report.failed[0].message.is_empty());
    let report_calls = api.get_report_calls();
    assert_eq!(report_calls.len(), 1);
    assert_reachability_report(
        &report_calls[0].1,
        TEST_PING_MAC_ADDRESS,
        TRANSPORT_NAME_PING,
    );
}

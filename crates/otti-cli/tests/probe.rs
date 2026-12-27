//! Fixed SSH, ADB, ping and TCP probes, command construction, validation and
//! parsers.

mod common;

use std::net::Ipv4Addr;

use common::constant::*;
use common::fake_probe::{
    FakeCommandResponse, FakeCommandRunner, build_failure_output, build_success_output,
};
use common::{bind_loopback_listener, get_closed_loopback_port};
use otti_cli::command_runner::{CommandError, ProbeCommand};
use otti_cli::constant::{
    ADB_COMMAND, ADB_CONNECT_ALREADY_CONNECTED_PREFIX, ADB_CONNECT_COMMAND,
    ADB_CONNECT_CONNECTED_PREFIX, ADB_GETPROP_COMMAND, ADB_MDNS_SERVICES_ARGUMENTS,
    ADB_MDNS_TARGET_PREFIX, ADB_PROPERTY_MODEL, ADB_PROPERTY_SERIAL, ADB_SELECT_DEVICE_FLAG,
    ADB_SHELL_COMMAND, LINE_TERMINATOR, PING_COMMAND, PING_COUNT_ARGUMENT, PING_COUNT_OPTION,
    PING6_COMMAND, SERIAL_PLACEHOLDER_VALUES, SSH_BATCH_MODE_OPTION, SSH_COMMAND,
    SSH_CONNECT_TIMEOUT_OPTION, SSH_OPTION_FLAG, SSH_PROBE_SCRIPT,
    SSH_STRICT_HOST_KEY_CHECKING_OPTION,
};
#[cfg(target_os = "macos")]
use otti_cli::constant::{PING_WAIT_MILLISECONDS, PING_WAIT_OPTION};
#[cfg(target_os = "linux")]
use otti_cli::constant::{PING_WAIT_OPTION, REACHABILITY_PROBE_TIMEOUT_SECONDS};
use otti_cli::probe::{
    AdbProbe, PingProbe, ProbeError, ProbeObservation, SshProbe, TcpProbe,
    build_adb_connect_command, build_adb_mdns_services_command, build_adb_probe_command,
    build_ping_probe_command, build_ssh_probe_command, parse_adb_connect_output,
    parse_adb_getprop_output, parse_adb_probe_output, parse_mac_address_lines, parse_product_uuid,
    parse_serial, parse_ssh_probe_output, resolve_adb_mdns_target, validate_adb_target,
    validate_ping_address, validate_ssh_destination, validate_tcp_target,
};
use otti_test_support::constant::TEST_MACHINE_ID;
use uuid::Uuid;

#[test]
fn parse_product_uuid_accepts_canonical_and_rejects_placeholders() {
    let expected: Uuid = TEST_PRODUCT_UUID.parse().expect("synthetic UUID");
    assert_eq!(parse_product_uuid(TEST_PRODUCT_UUID), Some(expected));
    assert_eq!(parse_product_uuid("Not Settable"), None);
    assert_eq!(parse_product_uuid(""), None);
}

#[test]
fn parse_serial_trims_and_rejects_placeholders() {
    assert_eq!(
        parse_serial(" SYNTHETIC-SERIAL-0001 \n").as_deref(),
        Some(TEST_PRODUCT_SERIAL)
    );
    assert_eq!(parse_serial(""), None);
    assert_eq!(parse_serial("  "), None);
    for placeholder in SERIAL_PLACEHOLDER_VALUES {
        assert_eq!(parse_serial(placeholder), None, "{placeholder}");
        let upper_placeholder = placeholder.to_ascii_uppercase();
        assert_eq!(parse_serial(&upper_placeholder), None, "{placeholder}");
    }
}

#[test]
fn ssh_probe_script_has_exact_interface_guard_lines() {
    let lines: Vec<&str> = SSH_PROBE_SCRIPT.lines().collect();
    assert!(lines.contains(&SSH_PROBE_LOOPBACK_CHECK_LINE));
    assert!(lines.contains(&SSH_PROBE_DEVICE_CHECK_LINE));
}

#[test]
fn ssh_probe_script_checks_otti_agent_install_markers() {
    for marker in SSH_PROBE_OTTI_AGENT_MARKERS {
        assert!(
            SSH_PROBE_SCRIPT.contains(marker),
            "SSH probe script does not check marker {marker}"
        );
    }
}

#[test]
fn parse_mac_address_lines_normalizes_sorts_and_deduplicates() {
    assert_eq!(
        parse_mac_address_lines(MAC_LINES_FIXTURE),
        vec![
            TEST_MAC_ADDRESS_ONE.to_owned(),
            TEST_MAC_ADDRESS_TWO.to_owned()
        ]
    );
}

#[test]
fn parse_ssh_probe_output_reads_identity_fields() {
    let observation = parse_ssh_probe_output(SSH_PROBE_OUTPUT_FIXTURE);
    assert_eq!(observation.machine_id.as_deref(), Some(TEST_MACHINE_ID));
    assert_eq!(
        observation.product_uuid,
        Some(TEST_PRODUCT_UUID.parse().expect("synthetic UUID"))
    );
    assert_eq!(observation.serial.as_deref(), Some(TEST_PRODUCT_SERIAL));
    assert_eq!(observation.model, None);
    assert_eq!(
        observation.mac_addresses,
        vec![
            TEST_MAC_ADDRESS_ONE.to_owned(),
            TEST_MAC_ADDRESS_TWO.to_owned()
        ]
    );
    assert!(observation.properties.is_empty());
    assert!(!observation.otti_agent_installed);
}

#[test]
fn parse_ssh_probe_output_reads_otti_agent_marker() {
    let observation = parse_ssh_probe_output(SSH_PROBE_OUTPUT_OTTI_AGENT_FIXTURE);
    assert_eq!(observation.machine_id.as_deref(), Some(TEST_MACHINE_ID));
    assert!(observation.otti_agent_installed);
}

#[test]
fn parse_ssh_probe_output_keeps_best_effort_fields_optional() {
    let observation = parse_ssh_probe_output(SSH_PROBE_OUTPUT_PLACEHOLDERS_FIXTURE);
    assert_eq!(observation.machine_id, None);
    assert_eq!(observation.product_uuid, None);
    assert_eq!(observation.serial, None);
    assert_eq!(
        observation.mac_addresses,
        vec![TEST_PLACEHOLDER_MAC_ADDRESS.to_owned()]
    );
    assert!(!observation.otti_agent_installed);
}

#[test]
fn parse_adb_getprop_output_reads_property_map() {
    let properties = parse_adb_getprop_output(ADB_GETPROP_FIXTURE);
    assert_eq!(
        properties.get(ADB_PROPERTY_SERIAL).map(String::as_str),
        Some(TEST_ADB_SERIAL)
    );
    assert_eq!(
        properties.get(ADB_PROPERTY_MODEL).map(String::as_str),
        Some(TEST_ADB_MODEL)
    );
    assert_eq!(
        properties
            .get(TEST_ADB_DEVICE_PROPERTY_KEY)
            .map(String::as_str),
        Some(TEST_ADB_DEVICE_PROPERTY_VALUE)
    );
}

#[test]
fn parse_adb_probe_output_extracts_serial_model_and_properties() {
    let observation = parse_adb_probe_output(ADB_GETPROP_FIXTURE);
    assert_eq!(observation.serial.as_deref(), Some(TEST_ADB_SERIAL));
    assert_eq!(observation.model.as_deref(), Some(TEST_ADB_MODEL));
    assert_eq!(observation.machine_id, None);
    assert_eq!(observation.product_uuid, None);
    assert!(observation.mac_addresses.is_empty());
    assert!(!observation.otti_agent_installed);
    assert_eq!(
        observation
            .properties
            .get(TEST_ADB_DEVICE_PROPERTY_KEY)
            .map(String::as_str),
        Some(TEST_ADB_DEVICE_PROPERTY_VALUE)
    );
}

#[test]
fn parse_adb_probe_output_never_reports_otti_agent_installed() {
    let observation = parse_adb_probe_output(ADB_GETPROP_OTTI_AGENT_FIXTURE);
    assert!(!observation.otti_agent_installed);
}

#[test]
fn parse_adb_probe_output_rejects_placeholder_serial() {
    let observation = parse_adb_probe_output(ADB_GETPROP_PLACEHOLDERS_FIXTURE);
    assert_eq!(observation.serial, None);
    assert_eq!(observation.model.as_deref(), Some(TEST_ADB_MODEL));
}

#[test]
fn resolve_adb_mdns_target_finds_instance() {
    assert_eq!(
        resolve_adb_mdns_target(ADB_MDNS_SERVICES_FIXTURE, TEST_ADB_MDNS_INSTANCE).as_deref(),
        Some(TEST_ADB_RESOLVED_TARGET)
    );
    assert_eq!(
        resolve_adb_mdns_target(ADB_MDNS_SERVICES_FIXTURE, "adb-missing-instance"),
        None
    );
}

#[test]
fn resolve_adb_mdns_target_finds_classic_instance() {
    assert_eq!(
        resolve_adb_mdns_target(
            ADB_MDNS_SERVICES_CLASSIC_FIXTURE,
            TEST_ADB_CLASSIC_MDNS_INSTANCE
        )
        .as_deref(),
        Some(TEST_ADB_CLASSIC_TARGET)
    );
}

#[test]
fn resolve_adb_mdns_target_prefers_tls_connect_over_classic() {
    assert_eq!(
        resolve_adb_mdns_target(
            ADB_MDNS_SERVICES_CLASSIC_FIXTURE,
            TEST_ADB_BOTH_MDNS_INSTANCE
        )
        .as_deref(),
        Some(TEST_ADB_BOTH_TLS_TARGET)
    );
}

#[test]
fn validate_ssh_destination_accepts_single_safe_argument() {
    validate_ssh_destination(TEST_SSH_DESTINATION).expect("host destination");
    validate_ssh_destination("user@host-a.example.test").expect("user destination");
}

#[test]
fn validate_ssh_destination_rejects_unsafe_values() {
    for destination in ["", "   ", "-oProxyCommand=synthetic", "host a", "host\na"] {
        let error = validate_ssh_destination(destination).expect_err(destination);
        assert!(matches!(error, ProbeError::InvalidSshDestination { .. }));
    }
}

#[test]
fn validate_adb_target_accepts_mdns_and_host_port() {
    let mdns_target = format!("{ADB_MDNS_TARGET_PREFIX}{TEST_ADB_MDNS_INSTANCE}");
    validate_adb_target(&mdns_target).expect("mdns target");
    validate_adb_target(TEST_ADB_EXPLICIT_TARGET).expect("host port target");
}

#[test]
fn validate_adb_target_rejects_malformed_values() {
    for target in [
        "",
        "mdns:",
        "host-without-port",
        "host:not-a-port",
        "host:0",
        ":5555",
        "host:70000",
        "host:5555 extra",
    ] {
        let error = validate_adb_target(target).expect_err(target);
        assert!(matches!(error, ProbeError::InvalidAdbTarget { .. }));
    }
}

#[test]
fn build_ssh_probe_command_uses_fixed_options_and_script() {
    let command = build_ssh_probe_command(TEST_SSH_DESTINATION).expect("ssh command");
    let expected = ProbeCommand::new(
        SSH_COMMAND,
        [
            SSH_OPTION_FLAG,
            SSH_BATCH_MODE_OPTION,
            SSH_OPTION_FLAG,
            SSH_STRICT_HOST_KEY_CHECKING_OPTION,
            SSH_OPTION_FLAG,
            SSH_CONNECT_TIMEOUT_OPTION,
            TEST_SSH_DESTINATION,
            SSH_PROBE_SCRIPT,
        ],
    );
    assert_eq!(command, expected);
}

#[test]
fn build_adb_mdns_services_command_is_fixed() {
    let expected = ProbeCommand::new(ADB_COMMAND, ADB_MDNS_SERVICES_ARGUMENTS);
    assert_eq!(build_adb_mdns_services_command(), expected);
}

#[test]
fn build_adb_probe_command_selects_target_and_reads_getprop() {
    let command = build_adb_probe_command(TEST_ADB_RESOLVED_TARGET).expect("adb command");
    let expected = ProbeCommand::new(
        ADB_COMMAND,
        [
            ADB_SELECT_DEVICE_FLAG,
            TEST_ADB_RESOLVED_TARGET,
            ADB_SHELL_COMMAND,
            ADB_GETPROP_COMMAND,
        ],
    );
    assert_eq!(command, expected);
}

#[test]
fn build_adb_connect_command_connects_resolved_target() {
    let command = build_adb_connect_command(TEST_ADB_RESOLVED_TARGET).expect("adb connect");
    let expected = ProbeCommand::new(ADB_COMMAND, [ADB_CONNECT_COMMAND, TEST_ADB_RESOLVED_TARGET]);
    assert_eq!(command, expected);
}

#[test]
fn build_adb_commands_reject_unresolved_or_invalid_targets() {
    let mdns_target = format!("{ADB_MDNS_TARGET_PREFIX}{TEST_ADB_MDNS_INSTANCE}");
    for target in [
        mdns_target.as_str(),
        "",
        "host-without-port",
        "host:not-a-port",
        ":5555",
    ] {
        let probe_error = build_adb_probe_command(target).expect_err(target);
        assert!(matches!(probe_error, ProbeError::InvalidAdbTarget { .. }));
        let connect_error = build_adb_connect_command(target).expect_err(target);
        assert!(matches!(connect_error, ProbeError::InvalidAdbTarget { .. }));
    }
}

#[test]
fn parse_adb_connect_output_accepts_connected_and_already_connected() {
    let connected_output = format!("{ADB_CONNECT_CONNECTED_PREFIX}{TEST_ADB_RESOLVED_TARGET}");
    parse_adb_connect_output(&connected_output, TEST_ADB_RESOLVED_TARGET).expect("connected");
    let already_connected_output =
        format!("{ADB_CONNECT_ALREADY_CONNECTED_PREFIX}{TEST_ADB_EXPLICIT_TARGET}");
    parse_adb_connect_output(&already_connected_output, TEST_ADB_EXPLICIT_TARGET)
        .expect("already connected");
}

#[test]
fn parse_adb_connect_output_rejects_failed_and_unexpected_output() {
    let error = parse_adb_connect_output(ADB_CONNECT_FAILED_FIXTURE, TEST_ADB_EXPLICIT_TARGET)
        .expect_err("failed connect");
    match error {
        ProbeError::AdbConnectFailed { target, detail } => {
            assert_eq!(target, TEST_ADB_EXPLICIT_TARGET);
            assert!(detail.contains(TEST_ADB_CONNECT_REFUSED_DETAIL));
        }
        other => panic!("expected AdbConnectFailed, got {other:?}"),
    }
    for output in ["", "unexpected adb output"] {
        let error = parse_adb_connect_output(output, TEST_ADB_EXPLICIT_TARGET)
            .expect_err("unexpected connect output");
        assert!(matches!(error, ProbeError::AdbConnectFailed { .. }));
    }
}

#[test]
fn ssh_probe_runs_one_fixed_command_through_runner() {
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        SSH_PROBE_OUTPUT_FIXTURE,
    ))]);
    let probe = SshProbe::new(&runner);
    let observation = probe.probe(TEST_SSH_DESTINATION).expect("ssh probe");
    assert_eq!(observation.machine_id.as_deref(), Some(TEST_MACHINE_ID));
    let commands = runner.get_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(
        commands[0],
        build_ssh_probe_command(TEST_SSH_DESTINATION).expect("ssh command")
    );
}

#[test]
fn adb_probe_resolves_mdns_then_reads_properties() {
    let connect_output = format!("{ADB_CONNECT_CONNECTED_PREFIX}{TEST_ADB_RESOLVED_TARGET}");
    let runner = FakeCommandRunner::new(vec![
        FakeCommandResponse::Output(build_success_output(ADB_MDNS_SERVICES_FIXTURE)),
        FakeCommandResponse::Output(build_success_output(&connect_output)),
        FakeCommandResponse::Output(build_success_output(ADB_GETPROP_FIXTURE)),
    ]);
    let probe = AdbProbe::new(&runner);
    let target = format!("{ADB_MDNS_TARGET_PREFIX}{TEST_ADB_MDNS_INSTANCE}");
    let observation = probe.probe(&target).expect("adb probe");
    assert_eq!(observation.serial.as_deref(), Some(TEST_ADB_SERIAL));
    assert_eq!(observation.model.as_deref(), Some(TEST_ADB_MODEL));
    let commands = runner.get_commands();
    assert_eq!(commands.len(), 3);
    assert_eq!(commands[0], build_adb_mdns_services_command());
    assert_eq!(
        commands[1],
        build_adb_connect_command(TEST_ADB_RESOLVED_TARGET).expect("adb connect command")
    );
    assert_eq!(
        commands[2],
        build_adb_probe_command(TEST_ADB_RESOLVED_TARGET).expect("adb command")
    );
}

#[test]
fn adb_probe_uses_explicit_target_without_mdns_lookup() {
    let connect_output =
        format!("{ADB_CONNECT_ALREADY_CONNECTED_PREFIX}{TEST_ADB_EXPLICIT_TARGET}");
    let runner = FakeCommandRunner::new(vec![
        FakeCommandResponse::Output(build_success_output(&connect_output)),
        FakeCommandResponse::Output(build_success_output(ADB_GETPROP_FIXTURE)),
    ]);
    let probe = AdbProbe::new(&runner);
    let observation = probe
        .probe(TEST_ADB_EXPLICIT_TARGET)
        .expect("explicit adb probe");
    assert_eq!(observation.serial.as_deref(), Some(TEST_ADB_SERIAL));
    let commands = runner.get_commands();
    assert_eq!(commands.len(), 2);
    assert_eq!(
        commands[0],
        build_adb_connect_command(TEST_ADB_EXPLICIT_TARGET).expect("adb connect command")
    );
    assert_eq!(
        commands[1],
        build_adb_probe_command(TEST_ADB_EXPLICIT_TARGET).expect("adb command")
    );
}

#[test]
fn adb_probe_rejects_failed_connect_without_reading_properties() {
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        ADB_CONNECT_FAILED_FIXTURE,
    ))]);
    let probe = AdbProbe::new(&runner);
    let error = probe
        .probe(TEST_ADB_EXPLICIT_TARGET)
        .expect_err("failed adb connect");
    match error {
        ProbeError::AdbConnectFailed { target, detail } => {
            assert_eq!(target, TEST_ADB_EXPLICIT_TARGET);
            assert!(detail.contains(TEST_ADB_CONNECT_REFUSED_DETAIL));
        }
        other => panic!("expected AdbConnectFailed, got {other:?}"),
    }
    assert_eq!(runner.get_commands().len(), 1);
}

#[test]
fn adb_probe_rejects_missing_mdns_instance() {
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        ADB_MDNS_SERVICES_FIXTURE,
    ))]);
    let probe = AdbProbe::new(&runner);
    let target = format!("{ADB_MDNS_TARGET_PREFIX}adb-missing-instance");
    let error = probe.probe(&target).expect_err("missing mDNS instance");
    assert!(matches!(error, ProbeError::MdnsInstanceNotFound { .. }));
}

#[test]
fn ssh_probe_reports_command_failure() {
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Failure(CommandError::Failed {
        program: SSH_COMMAND.to_owned(),
        message: "synthetic failure".to_owned(),
    })]);
    let probe = SshProbe::new(&runner);
    let error = probe
        .probe(TEST_SSH_DESTINATION)
        .expect_err("probe failure");
    assert!(matches!(error, ProbeError::Command(_)));
}

#[test]
fn resolve_adb_mdns_target_requires_connect_service() {
    assert_eq!(
        resolve_adb_mdns_target(ADB_MDNS_SERVICES_PAIRING_FIXTURE, TEST_ADB_MDNS_INSTANCE),
        None
    );
    assert_eq!(
        resolve_adb_mdns_target(
            ADB_MDNS_SERVICES_PAIRING_FIXTURE,
            TEST_ADB_SECOND_MDNS_INSTANCE
        )
        .as_deref(),
        Some(TEST_ADB_SECOND_RESOLVED_TARGET)
    );
}

#[test]
fn resolve_adb_mdns_target_accepts_trailing_dot_service_type() {
    assert_eq!(
        resolve_adb_mdns_target(
            ADB_MDNS_SERVICES_TRAILING_DOT_FIXTURE,
            TEST_ADB_MDNS_INSTANCE
        )
        .as_deref(),
        Some(TEST_ADB_RESOLVED_TARGET)
    );
}

#[test]
fn validate_ping_address_accepts_ipv4_and_ipv6_literals() {
    validate_ping_address(TEST_PING_IPV4_ADDRESS).expect("IPv4 ping address");
    validate_ping_address(TEST_PING_IPV6_ADDRESS).expect("IPv6 ping address");
    validate_ping_address(TEST_TCP_IPV4_ADDRESS).expect("second IPv4 ping address");
    validate_ping_address(TEST_TCP_IPV6_ADDRESS).expect("second IPv6 ping address");
}

#[test]
fn validate_ping_address_rejects_non_literals() {
    let invalid_addresses = [
        TEST_SSH_DESTINATION.to_owned(),
        String::new(),
        PING_COUNT_OPTION.to_owned(),
        format!(
            "{}{}",
            TEST_PING_IPV4_ADDRESS, TEST_PROBE_ADDRESS_WHITESPACE
        ),
        format!(
            "{}{}",
            TEST_PROBE_ADDRESS_WHITESPACE, TEST_PING_IPV4_ADDRESS
        ),
        format!("{}{}", TEST_PING_IPV4_ADDRESS, LINE_TERMINATOR),
    ];
    for address in invalid_addresses {
        let error = validate_ping_address(&address).expect_err(&address);
        assert!(
            matches!(error, ProbeError::InvalidPingAddress { value } if value == address),
            "unexpected error for {address:?}"
        );
    }
}

#[test]
fn validate_tcp_target_accepts_ip_literals_and_valid_ports() {
    validate_tcp_target(TEST_PING_IPV4_ADDRESS, TEST_TCP_PORT).expect("IPv4 TCP target");
    validate_tcp_target(TEST_TCP_IPV6_ADDRESS, TEST_TCP_PORT).expect("IPv6 TCP target");
    validate_tcp_target(TEST_TCP_IPV4_ADDRESS, TEST_TCP4_PORT).expect("second IPv4 TCP target");
}

#[test]
fn validate_tcp_target_rejects_invalid_addresses_and_zero_port() {
    let invalid_targets = [
        (TEST_SSH_DESTINATION.to_owned(), TEST_TCP_PORT),
        (String::new(), TEST_TCP_PORT),
        (
            format!(
                "{}{}",
                TEST_PROBE_ADDRESS_WHITESPACE, TEST_PING_IPV4_ADDRESS
            ),
            TEST_TCP_PORT,
        ),
        (TEST_PING_IPV4_ADDRESS.to_owned(), 0),
        (TEST_TCP_IPV6_ADDRESS.to_owned(), 0),
    ];
    for (address, port) in invalid_targets {
        let error = validate_tcp_target(&address, port).expect_err(&address);
        assert!(
            matches!(
                error,
                ProbeError::InvalidTcpTarget {
                    address: ref rejected_address,
                    port: rejected_port,
                } if rejected_address == &address && rejected_port == port
            ),
            "unexpected error for {address:?}:{port}"
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn build_ping_probe_command_uses_macos_arguments() {
    let ipv4_command = build_ping_probe_command(TEST_PING_IPV4_ADDRESS).expect("IPv4 ping command");
    assert_eq!(
        ipv4_command,
        ProbeCommand::new(
            PING_COMMAND,
            vec![
                PING_COUNT_OPTION.to_owned(),
                PING_COUNT_ARGUMENT.to_owned(),
                PING_WAIT_OPTION.to_owned(),
                PING_WAIT_MILLISECONDS.to_string(),
                TEST_PING_IPV4_ADDRESS.to_owned(),
            ],
        )
    );
    let ipv6_command = build_ping_probe_command(TEST_PING_IPV6_ADDRESS).expect("IPv6 ping command");
    assert_eq!(
        ipv6_command,
        ProbeCommand::new(
            PING6_COMMAND,
            vec![
                PING_COUNT_OPTION.to_owned(),
                PING_COUNT_ARGUMENT.to_owned(),
                TEST_PING_IPV6_ADDRESS.to_owned(),
            ],
        )
    );
}

#[cfg(target_os = "linux")]
#[test]
fn build_ping_probe_command_uses_linux_arguments() {
    let ipv4_command = build_ping_probe_command(TEST_PING_IPV4_ADDRESS).expect("IPv4 ping command");
    assert_eq!(
        ipv4_command,
        ProbeCommand::new(
            PING_COMMAND,
            vec![
                PING_COUNT_OPTION.to_owned(),
                PING_COUNT_ARGUMENT.to_owned(),
                PING_WAIT_OPTION.to_owned(),
                REACHABILITY_PROBE_TIMEOUT_SECONDS.to_string(),
                TEST_PING_IPV4_ADDRESS.to_owned(),
            ],
        )
    );
    let ipv6_command = build_ping_probe_command(TEST_PING_IPV6_ADDRESS).expect("IPv6 ping command");
    assert_eq!(
        ipv6_command,
        ProbeCommand::new(
            PING6_COMMAND,
            vec![
                PING_COUNT_OPTION.to_owned(),
                PING_COUNT_ARGUMENT.to_owned(),
                PING_WAIT_OPTION.to_owned(),
                REACHABILITY_PROBE_TIMEOUT_SECONDS.to_string(),
                TEST_PING_IPV6_ADDRESS.to_owned(),
            ],
        )
    );
}

#[test]
fn ping_probe_runs_fixed_command_and_returns_empty_observation() {
    let runner =
        FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(""))]);
    let observation = PingProbe::new(&runner)
        .probe(TEST_PING_IPV4_ADDRESS)
        .expect("ping probe");
    assert_eq!(observation, ProbeObservation::default());
    let commands = runner.get_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(
        commands[0],
        build_ping_probe_command(TEST_PING_IPV4_ADDRESS).expect("ping command")
    );
}

#[test]
fn ping_probe_reports_command_failure() {
    let output_runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(
        build_failure_output(TEST_PROBE_FAILURE_MESSAGE),
    )]);
    let error = PingProbe::new(&output_runner)
        .probe(TEST_PING_IPV4_ADDRESS)
        .expect_err("ping command failure");
    assert!(matches!(
        error,
        ProbeError::Command(CommandError::Failed { program, message })
            if program == PING_COMMAND && message == TEST_PROBE_FAILURE_MESSAGE
    ));
    let failure_runner =
        FakeCommandRunner::new(vec![FakeCommandResponse::Failure(CommandError::Failed {
            program: PING_COMMAND.to_owned(),
            message: TEST_PROBE_FAILURE_MESSAGE.to_owned(),
        })]);
    let error = PingProbe::new(&failure_runner)
        .probe(TEST_PING_IPV4_ADDRESS)
        .expect_err("runner failure");
    assert!(matches!(
        error,
        ProbeError::Command(CommandError::Failed { program, message })
            if program == PING_COMMAND && message == TEST_PROBE_FAILURE_MESSAGE
    ));
}

#[test]
fn ping_probe_rejects_invalid_address_without_running_command() {
    let runner = FakeCommandRunner::new(Vec::new());
    let error = PingProbe::new(&runner)
        .probe(TEST_SSH_DESTINATION)
        .expect_err("invalid ping address");
    assert!(matches!(error, ProbeError::InvalidPingAddress { .. }));
    assert!(runner.get_commands().is_empty());
}

#[test]
fn tcp_probe_connects_to_loopback_listener() {
    let (listener, port) = bind_loopback_listener();
    let address = Ipv4Addr::LOCALHOST.to_string();
    let observation = TcpProbe.probe(&address, port).expect("TCP probe");
    assert_eq!(observation, ProbeObservation::default());
    drop(listener);
}

#[test]
fn tcp_probe_reports_connection_failure() {
    let port = get_closed_loopback_port();
    let address = Ipv4Addr::LOCALHOST.to_string();
    let error = TcpProbe
        .probe(&address, port)
        .expect_err("closed loopback port");
    assert!(matches!(
        error,
        ProbeError::TcpConnectFailed {
            address: rejected_address,
            port: rejected_port,
            ..
        } if rejected_address == address && rejected_port == port
    ));
}

#[test]
fn tcp_probe_rejects_invalid_target_before_connecting() {
    let error = TcpProbe
        .probe(TEST_SSH_DESTINATION, TEST_TCP_PORT)
        .expect_err("invalid TCP address");
    assert!(matches!(error, ProbeError::InvalidTcpTarget { .. }));
    let error = TcpProbe
        .probe(TEST_PING_IPV4_ADDRESS, 0)
        .expect_err("zero TCP port");
    assert!(matches!(error, ProbeError::InvalidTcpTarget { .. }));
}

//! Read-only host network discovery commands, parsers, report formatting and
//! runner integration.

mod common;

use common::constant::*;
use common::fake_probe::{FakeCommandResponse, FakeCommandRunner, build_success_output};
use otti_cli::cli::DiscoverOptions;
use otti_cli::command_runner::{CommandError, ProbeCommand};
use otti_cli::constant::{
    ARP_COMMAND, CAT_COMMAND, COMMAND_FAILED_MESSAGE_PREFIX, COMMAND_FAILED_MESSAGE_SEPARATOR,
    DISCOVER_SHOW_ALL_ARGUMENT, DISCOVER_SOURCE_DNS_RESOLVERS,
    DISCOVER_SOURCE_IPV4_DEFAULT_GATEWAYS, DISCOVER_SOURCE_IPV4_NEIGHBOURS,
    DISCOVER_SOURCE_IPV6_DEFAULT_GATEWAYS, DISCOVER_SOURCE_IPV6_NEIGHBOURS,
    DISCOVER_WARNING_FAILURE_SEPARATOR, IP_COMMAND, IP_ROUTE_DEFAULT_ARGUMENTS,
    IP4_NEIGH_ARGUMENTS, IP6_NEIGH_ARGUMENTS, IP6_ROUTE_DEFAULT_ARGUMENTS, NDP_COMMAND,
    NETSTAT_COMMAND, NETSTAT_ROUTE_ARGUMENT, OUTPUT_FIELD_LABEL_SEPARATOR, RESOLV_CONF_PATH,
    RESOLVECTL_COMMAND, RESOLVECTL_STATUS_ARGUMENT, ROUTE_COMMAND, ROUTE_NUMERIC_ARGUMENT,
    SCUTIL_COMMAND, SCUTIL_DNS_ARGUMENT,
};
use otti_cli::discover::{
    AddressFamily, DefaultGateway, DiscoverPlatform, DiscoverReport, Neighbour,
    build_discover_commands, discover_host_facts_for_platform, format_discover_report,
    parse_default_gateways, parse_dns_resolvers, parse_neighbours, resolve_discover_platform,
    run_discover_with_runner,
};
use otti_cli::error::{CliError, CommandExitCode};

fn build_expected_command(program: &str, arguments: &[&str]) -> ProbeCommand {
    ProbeCommand {
        program: program.to_owned(),
        arguments: arguments.iter().map(|value| (*value).to_owned()).collect(),
    }
}

fn build_expected_gateway(gateway: &str, interface: &str, family: AddressFamily) -> DefaultGateway {
    DefaultGateway {
        gateway: gateway.to_owned(),
        interface: interface.to_owned(),
        family,
    }
}

fn build_expected_neighbour(
    address: &str,
    mac_address: Option<&str>,
    interface: &str,
    family: AddressFamily,
) -> Neighbour {
    Neighbour {
        address: address.to_owned(),
        mac_address: mac_address.map(str::to_owned),
        interface: interface.to_owned(),
        family,
    }
}

fn build_success_response(output: &str) -> FakeCommandResponse {
    FakeCommandResponse::Output(build_success_output(output))
}

fn build_command_failure_response(program: &str, message: &str) -> FakeCommandResponse {
    FakeCommandResponse::Failure(CommandError::Failed {
        program: program.to_owned(),
        message: message.to_owned(),
    })
}

fn build_macos_success_runner() -> FakeCommandRunner {
    FakeCommandRunner::new(vec![
        build_success_response(DISCOVER_MACOS_NETSTAT_RN_FIXTURE),
        build_success_response(DISCOVER_MACOS_SCUTIL_DNS_FIXTURE),
        build_success_response(DISCOVER_MACOS_ARP_AN_FIXTURE),
        build_success_response(DISCOVER_MACOS_NDP_AN_FIXTURE),
    ])
}

fn build_all_failure_runner(platform: DiscoverPlatform) -> FakeCommandRunner {
    let responses = build_discover_commands(platform)
        .into_iter()
        .map(|command| {
            build_command_failure_response(&command.program, DISCOVER_TEST_FAILURE_DETAIL)
        })
        .collect();
    FakeCommandRunner::new(responses)
}

fn build_partial_failure_runner() -> FakeCommandRunner {
    FakeCommandRunner::new(vec![
        build_command_failure_response(IP_COMMAND, DISCOVER_TEST_FAILURE_DETAIL),
        build_command_failure_response(ROUTE_COMMAND, DISCOVER_TEST_FALLBACK_FAILURE_DETAIL),
        build_success_response(DISCOVER_LINUX_IP_ROUTE6_DEFAULT_FIXTURE),
        build_command_failure_response(RESOLVECTL_COMMAND, DISCOVER_TEST_FAILURE_DETAIL),
        build_command_failure_response(CAT_COMMAND, DISCOVER_TEST_FALLBACK_FAILURE_DETAIL),
        build_success_response(DISCOVER_LINUX_ARP_AN_FIXTURE),
        build_success_response(EMPTY_TEXT),
    ])
}

fn build_expected_first_warning() -> String {
    [
        DISCOVER_SOURCE_IPV4_DEFAULT_GATEWAYS,
        OUTPUT_FIELD_LABEL_SEPARATOR,
        COMMAND_FAILED_MESSAGE_PREFIX,
        IP_COMMAND,
        COMMAND_FAILED_MESSAGE_SEPARATOR,
        DISCOVER_TEST_SANITIZED_FAILURE_DETAIL,
        DISCOVER_WARNING_FAILURE_SEPARATOR,
        COMMAND_FAILED_MESSAGE_PREFIX,
        ROUTE_COMMAND,
        COMMAND_FAILED_MESSAGE_SEPARATOR,
        DISCOVER_TEST_FALLBACK_FAILURE_DETAIL,
    ]
    .concat()
}

fn build_expected_second_warning() -> String {
    [
        DISCOVER_SOURCE_DNS_RESOLVERS,
        OUTPUT_FIELD_LABEL_SEPARATOR,
        COMMAND_FAILED_MESSAGE_PREFIX,
        RESOLVECTL_COMMAND,
        COMMAND_FAILED_MESSAGE_SEPARATOR,
        DISCOVER_TEST_SANITIZED_FAILURE_DETAIL,
        DISCOVER_WARNING_FAILURE_SEPARATOR,
        COMMAND_FAILED_MESSAGE_PREFIX,
        CAT_COMMAND,
        COMMAND_FAILED_MESSAGE_SEPARATOR,
        DISCOVER_TEST_FALLBACK_FAILURE_DETAIL,
    ]
    .concat()
}

#[test]
fn build_discover_commands_macos_lists_read_only_commands_in_order() {
    let expected = vec![
        build_expected_command(NETSTAT_COMMAND, &[NETSTAT_ROUTE_ARGUMENT]),
        build_expected_command(SCUTIL_COMMAND, &[SCUTIL_DNS_ARGUMENT]),
        build_expected_command(ARP_COMMAND, &[DISCOVER_SHOW_ALL_ARGUMENT]),
        build_expected_command(NDP_COMMAND, &[DISCOVER_SHOW_ALL_ARGUMENT]),
    ];
    assert_eq!(build_discover_commands(DiscoverPlatform::Macos), expected);
}

#[test]
fn build_discover_commands_linux_lists_commands_and_fallbacks_in_order() {
    let expected = vec![
        build_expected_command(IP_COMMAND, &IP_ROUTE_DEFAULT_ARGUMENTS),
        build_expected_command(ROUTE_COMMAND, &[ROUTE_NUMERIC_ARGUMENT]),
        build_expected_command(IP_COMMAND, &IP6_ROUTE_DEFAULT_ARGUMENTS),
        build_expected_command(RESOLVECTL_COMMAND, &[RESOLVECTL_STATUS_ARGUMENT]),
        build_expected_command(CAT_COMMAND, &[RESOLV_CONF_PATH]),
        build_expected_command(IP_COMMAND, &IP4_NEIGH_ARGUMENTS),
        build_expected_command(ARP_COMMAND, &[DISCOVER_SHOW_ALL_ARGUMENT]),
        build_expected_command(IP_COMMAND, &IP6_NEIGH_ARGUMENTS),
    ];
    assert_eq!(build_discover_commands(DiscoverPlatform::Linux), expected);
}

#[test]
fn resolve_discover_platform_matches_build_target() {
    let expected = if cfg!(target_os = "macos") {
        DiscoverPlatform::Macos
    } else {
        DiscoverPlatform::Linux
    };
    assert_eq!(resolve_discover_platform(), expected);
}

#[test]
fn parse_default_gateways_macos_parses_fixture() {
    let expected = vec![
        build_expected_gateway("198.51.100.1", "en0", AddressFamily::Ipv4),
        build_expected_gateway("2001:db8:1::1", "utun0", AddressFamily::Ipv6),
        build_expected_gateway("fe80::1", "en0", AddressFamily::Ipv6),
    ];
    assert_eq!(
        parse_default_gateways(DiscoverPlatform::Macos, DISCOVER_MACOS_NETSTAT_RN_FIXTURE),
        expected
    );
}

#[test]
fn parse_default_gateways_linux_parses_supported_formats() {
    let expected = vec![
        build_expected_gateway("198.51.100.1", "eth0", AddressFamily::Ipv4),
        build_expected_gateway("198.51.100.10", "eth1", AddressFamily::Ipv4),
        build_expected_gateway("198.51.100.20", "eth0", AddressFamily::Ipv4),
        build_expected_gateway("2001:db8:1::1", "eth0", AddressFamily::Ipv6),
        build_expected_gateway("fe80::1", "eth0", AddressFamily::Ipv6),
    ];
    assert_eq!(
        parse_default_gateways(
            DiscoverPlatform::Linux,
            DISCOVER_LINUX_GATEWAYS_PARSER_FIXTURE
        ),
        expected
    );
}

#[test]
fn parse_default_gateways_linux_parses_each_command_fixture() {
    assert_eq!(
        parse_default_gateways(
            DiscoverPlatform::Linux,
            DISCOVER_LINUX_IP_ROUTE_DEFAULT_FIXTURE
        ),
        vec![build_expected_gateway(
            "198.51.100.1",
            "eth0",
            AddressFamily::Ipv4
        )]
    );
    assert_eq!(
        parse_default_gateways(DiscoverPlatform::Linux, DISCOVER_LINUX_ROUTE_N_FIXTURE),
        vec![build_expected_gateway(
            "198.51.100.1",
            "eth0",
            AddressFamily::Ipv4
        )]
    );
    assert_eq!(
        parse_default_gateways(
            DiscoverPlatform::Linux,
            DISCOVER_LINUX_IP_ROUTE6_DEFAULT_FIXTURE
        ),
        vec![build_expected_gateway(
            "2001:db8:1::1",
            "eth0",
            AddressFamily::Ipv6
        )]
    );
}

#[test]
fn parse_dns_resolvers_macos_parses_fixture() {
    let expected = vec![
        "198.51.100.53".to_owned(),
        "198.51.100.54".to_owned(),
        "2001:db8:1::53".to_owned(),
        "fe80::53".to_owned(),
    ];
    assert_eq!(
        parse_dns_resolvers(DiscoverPlatform::Macos, DISCOVER_MACOS_SCUTIL_DNS_FIXTURE),
        expected
    );
}

#[test]
fn parse_dns_resolvers_linux_parses_resolvectl_and_resolv_conf() {
    let resolvectl_expected = vec![
        "198.51.100.53".to_owned(),
        "198.51.100.54".to_owned(),
        "2001:db8:1::53".to_owned(),
        "fe80::53".to_owned(),
        "fe80::54".to_owned(),
    ];
    assert_eq!(
        parse_dns_resolvers(
            DiscoverPlatform::Linux,
            DISCOVER_LINUX_RESOLVECTL_STATUS_FIXTURE
        ),
        resolvectl_expected
    );
    let resolv_conf_expected = vec!["198.51.100.53".to_owned(), "2001:db8:1::53".to_owned()];
    assert_eq!(
        parse_dns_resolvers(DiscoverPlatform::Linux, DISCOVER_LINUX_RESOLV_CONF_FIXTURE),
        resolv_conf_expected
    );
}

#[test]
fn parse_neighbours_macos_parses_arp_and_ndp_fixtures() {
    let expected_arp = vec![
        build_expected_neighbour(
            "192.0.2.30",
            Some("02:00:00:aa:bb:30"),
            "en0",
            AddressFamily::Ipv4,
        ),
        build_expected_neighbour("192.0.2.31", None, "en0", AddressFamily::Ipv4),
        build_expected_neighbour(
            "192.0.2.32",
            Some("02:00:00:aa:bb:32"),
            "en1",
            AddressFamily::Ipv4,
        ),
        build_expected_neighbour("192.0.2.33", None, "en0", AddressFamily::Ipv4),
        build_expected_neighbour("192.0.2.34", None, "en0", AddressFamily::Ipv4),
        build_expected_neighbour("192.0.2.35", None, "en0", AddressFamily::Ipv4),
    ];
    assert_eq!(
        parse_neighbours(DiscoverPlatform::Macos, DISCOVER_MACOS_ARP_AN_FIXTURE),
        expected_arp
    );
    let expected_ndp = vec![
        build_expected_neighbour(
            "2001:db8:1::30",
            Some("02:00:00:aa:bb:30"),
            "en0",
            AddressFamily::Ipv6,
        ),
        build_expected_neighbour("2001:db8:1::31", None, "en0", AddressFamily::Ipv6),
        build_expected_neighbour("2001:db8:1::32", None, "en1", AddressFamily::Ipv6),
        build_expected_neighbour(
            "fe80::30",
            Some("02:00:00:aa:bb:33"),
            "en0",
            AddressFamily::Ipv6,
        ),
    ];
    assert_eq!(
        parse_neighbours(DiscoverPlatform::Macos, DISCOVER_MACOS_NDP_AN_FIXTURE),
        expected_ndp
    );
}

#[test]
fn parse_neighbours_linux_parses_ip_neigh_and_arp_fixtures() {
    let expected = vec![
        build_expected_neighbour(
            "192.0.2.30",
            Some("02:00:00:aa:bb:30"),
            "eth0",
            AddressFamily::Ipv4,
        ),
        build_expected_neighbour("192.0.2.31", None, "eth0", AddressFamily::Ipv4),
        build_expected_neighbour(
            "192.0.2.32",
            Some("02:00:00:aa:bb:32"),
            "eth1",
            AddressFamily::Ipv4,
        ),
        build_expected_neighbour("192.0.2.33", None, "eth0", AddressFamily::Ipv4),
        build_expected_neighbour("192.0.2.35", None, "eth0", AddressFamily::Ipv4),
        build_expected_neighbour(
            "192.0.2.36",
            Some("02:00:00:aa:bb:36"),
            "eth0",
            AddressFamily::Ipv4,
        ),
        build_expected_neighbour("192.0.2.37", None, "eth1", AddressFamily::Ipv4),
        build_expected_neighbour(
            "192.0.2.39",
            Some("02:00:00:aa:bb:39"),
            "eth0",
            AddressFamily::Ipv4,
        ),
        build_expected_neighbour(
            "192.0.2.40",
            Some("02:00:00:aa:bb:40"),
            "eth0",
            AddressFamily::Ipv4,
        ),
        build_expected_neighbour(
            "2001:db8:1::30",
            Some("02:00:00:aa:bb:33"),
            "eth0",
            AddressFamily::Ipv6,
        ),
        build_expected_neighbour("2001:db8:1::31", None, "eth0", AddressFamily::Ipv6),
        build_expected_neighbour(
            "fe80::30",
            Some("02:00:00:aa:bb:33"),
            "eth0",
            AddressFamily::Ipv6,
        ),
    ];
    assert_eq!(
        parse_neighbours(DiscoverPlatform::Linux, DISCOVER_LINUX_IP_NEIGH_FIXTURE),
        expected
    );
    let expected_arp = vec![
        build_expected_neighbour(
            "198.51.100.30",
            Some("02:00:00:aa:bb:30"),
            "eth0",
            AddressFamily::Ipv4,
        ),
        build_expected_neighbour("198.51.100.31", None, "eth0", AddressFamily::Ipv4),
    ];
    assert_eq!(
        parse_neighbours(DiscoverPlatform::Linux, DISCOVER_LINUX_ARP_AN_FIXTURE),
        expected_arp
    );
}

#[test]
fn discover_host_facts_for_platform_macos_combines_sources_into_report() {
    let runner = build_macos_success_runner();
    let report = discover_host_facts_for_platform(DiscoverPlatform::Macos, &runner);
    assert_eq!(report.platform, DiscoverPlatform::Macos);
    assert!(report.warnings.is_empty());
    assert_eq!(
        runner.get_commands(),
        build_discover_commands(DiscoverPlatform::Macos)
    );
    assert_eq!(
        format_discover_report(&report, false).expect("human report"),
        DISCOVER_REPORT_HUMAN_FIXTURE
    );
    assert_eq!(
        format_discover_report(&report, true).expect("json report"),
        DISCOVER_REPORT_JSON_FIXTURE
    );
    let parsed: DiscoverReport =
        serde_json::from_str(DISCOVER_REPORT_JSON_FIXTURE).expect("json fixture");
    assert_eq!(parsed, report);
}

#[test]
fn format_discover_report_renders_empty_sections() {
    let report = DiscoverReport {
        platform: DiscoverPlatform::Linux,
        default_gateways: Vec::new(),
        dns_resolvers: Vec::new(),
        neighbours: Vec::new(),
        warnings: Vec::new(),
    };
    assert_eq!(
        format_discover_report(&report, false).expect("empty human report"),
        DISCOVER_REPORT_EMPTY_HUMAN_FIXTURE
    );
}

#[test]
fn discover_host_facts_for_platform_linux_skips_fallbacks_after_primary_success() {
    let runner = FakeCommandRunner::new(vec![
        build_success_response(DISCOVER_LINUX_IP_ROUTE_DEFAULT_FIXTURE),
        build_success_response(DISCOVER_LINUX_IP_ROUTE6_DEFAULT_FIXTURE),
        build_success_response(DISCOVER_LINUX_RESOLVECTL_STATUS_FIXTURE),
        build_success_response(DISCOVER_LINUX_IP_NEIGH_FIXTURE),
        build_success_response(EMPTY_TEXT),
    ]);
    let report = discover_host_facts_for_platform(DiscoverPlatform::Linux, &runner);
    assert!(report.warnings.is_empty());
    let expected_commands = vec![
        build_expected_command(IP_COMMAND, &IP_ROUTE_DEFAULT_ARGUMENTS),
        build_expected_command(IP_COMMAND, &IP6_ROUTE_DEFAULT_ARGUMENTS),
        build_expected_command(RESOLVECTL_COMMAND, &[RESOLVECTL_STATUS_ARGUMENT]),
        build_expected_command(IP_COMMAND, &IP4_NEIGH_ARGUMENTS),
        build_expected_command(IP_COMMAND, &IP6_NEIGH_ARGUMENTS),
    ];
    assert_eq!(runner.get_commands(), expected_commands);
    assert_eq!(
        report.default_gateways,
        vec![
            build_expected_gateway("198.51.100.1", "eth0", AddressFamily::Ipv4),
            build_expected_gateway("2001:db8:1::1", "eth0", AddressFamily::Ipv6),
        ]
    );
    assert_eq!(
        report.neighbours,
        parse_neighbours(DiscoverPlatform::Linux, DISCOVER_LINUX_IP_NEIGH_FIXTURE)
    );
}

#[test]
fn discover_host_facts_for_platform_linux_uses_fallbacks_without_warnings() {
    let runner = FakeCommandRunner::new(vec![
        build_command_failure_response(IP_COMMAND, DISCOVER_TEST_FAILURE_DETAIL),
        build_success_response(DISCOVER_LINUX_ROUTE_N_FIXTURE),
        build_success_response(EMPTY_TEXT),
        build_command_failure_response(RESOLVECTL_COMMAND, DISCOVER_TEST_FAILURE_DETAIL),
        build_success_response(DISCOVER_LINUX_RESOLV_CONF_FIXTURE),
        build_command_failure_response(IP_COMMAND, DISCOVER_TEST_FAILURE_DETAIL),
        build_success_response(DISCOVER_LINUX_ARP_AN_FIXTURE),
        build_success_response(EMPTY_TEXT),
    ]);
    let report = discover_host_facts_for_platform(DiscoverPlatform::Linux, &runner);
    assert!(report.warnings.is_empty());
    assert_eq!(
        runner.get_commands(),
        build_discover_commands(DiscoverPlatform::Linux)
    );
    assert_eq!(
        report.default_gateways,
        vec![build_expected_gateway(
            "198.51.100.1",
            "eth0",
            AddressFamily::Ipv4
        )]
    );
    assert_eq!(
        report.dns_resolvers,
        vec!["198.51.100.53".to_owned(), "2001:db8:1::53".to_owned()]
    );
    assert_eq!(
        report.neighbours,
        parse_neighbours(DiscoverPlatform::Linux, DISCOVER_LINUX_ARP_AN_FIXTURE)
    );
}

#[test]
fn discover_host_facts_for_platform_records_one_sanitized_warning_per_failed_source() {
    let runner = build_partial_failure_runner();
    let report = discover_host_facts_for_platform(DiscoverPlatform::Linux, &runner);
    assert_eq!(
        report.warnings,
        vec![
            build_expected_first_warning(),
            build_expected_second_warning()
        ]
    );
    assert_eq!(
        report.default_gateways,
        vec![build_expected_gateway(
            "2001:db8:1::1",
            "eth0",
            AddressFamily::Ipv6
        )]
    );
    assert!(report.dns_resolvers.is_empty());
    assert_eq!(
        report.neighbours,
        parse_neighbours(DiscoverPlatform::Linux, DISCOVER_LINUX_ARP_AN_FIXTURE)
    );
}

#[test]
fn discover_host_facts_for_platform_records_one_warning_for_every_failed_source() {
    let runner = build_all_failure_runner(DiscoverPlatform::Linux);
    let report = discover_host_facts_for_platform(DiscoverPlatform::Linux, &runner);
    assert_eq!(report.platform, DiscoverPlatform::Linux);
    assert!(report.default_gateways.is_empty());
    assert!(report.dns_resolvers.is_empty());
    assert!(report.neighbours.is_empty());
    let expected_labels = [
        DISCOVER_SOURCE_IPV4_DEFAULT_GATEWAYS,
        DISCOVER_SOURCE_IPV6_DEFAULT_GATEWAYS,
        DISCOVER_SOURCE_DNS_RESOLVERS,
        DISCOVER_SOURCE_IPV4_NEIGHBOURS,
        DISCOVER_SOURCE_IPV6_NEIGHBOURS,
    ];
    assert_eq!(report.warnings.len(), expected_labels.len());
    for (warning, label) in report.warnings.iter().zip(expected_labels) {
        assert!(warning.starts_with(label));
        assert!(warning.contains(DISCOVER_TEST_SANITIZED_FAILURE_DETAIL));
        assert!(!warning.contains('\n'));
        assert!(!warning.contains("probe command"));
    }
    assert_eq!(
        runner.get_commands(),
        build_discover_commands(DiscoverPlatform::Linux)
    );
}

#[test]
fn run_discover_with_runner_writes_json_report_for_all_success() {
    let runner = build_macos_success_runner();
    let mut output = Vec::new();
    let options = DiscoverOptions { json: true };
    run_discover_with_runner(&options, &mut output, DiscoverPlatform::Macos, &runner)
        .expect("discovery run");
    assert_eq!(
        String::from_utf8(output).expect("utf8 output"),
        DISCOVER_REPORT_JSON_FIXTURE
    );
}

#[test]
fn run_discover_with_runner_writes_human_report_when_some_sources_fail() {
    let report =
        discover_host_facts_for_platform(DiscoverPlatform::Linux, &build_partial_failure_runner());
    let expected_text = format_discover_report(&report, false).expect("expected report");
    let mut output = Vec::new();
    let options = DiscoverOptions { json: false };
    run_discover_with_runner(
        &options,
        &mut output,
        DiscoverPlatform::Linux,
        &build_partial_failure_runner(),
    )
    .expect("partial discovery succeeds");
    let text = String::from_utf8(output).expect("utf8 output");
    assert_eq!(text, expected_text);
    assert!(text.contains(build_expected_first_warning().as_str()));
}

#[test]
fn run_discover_with_runner_writes_json_report_and_fails_when_all_sources_fail() {
    let report = discover_host_facts_for_platform(
        DiscoverPlatform::Linux,
        &build_all_failure_runner(DiscoverPlatform::Linux),
    );
    let expected_text = format_discover_report(&report, true).expect("expected report");
    let mut output = Vec::new();
    let options = DiscoverOptions { json: true };
    let error = run_discover_with_runner(
        &options,
        &mut output,
        DiscoverPlatform::Linux,
        &build_all_failure_runner(DiscoverPlatform::Linux),
    )
    .expect_err("all sources fail");
    assert!(matches!(&error, CliError::DiscoverFailed));
    assert_eq!(error.get_exit_code(), CommandExitCode::Domain);
    let text = String::from_utf8(output).expect("utf8 output");
    assert_eq!(text, expected_text);
    let value: serde_json::Value = serde_json::from_str(&text).expect("json report");
    assert_eq!(
        value
            .get("warnings")
            .and_then(serde_json::Value::as_array)
            .map(Vec::len),
        Some(5)
    );
    assert_eq!(
        value
            .get("default_gateways")
            .and_then(serde_json::Value::as_array)
            .map(Vec::len),
        Some(0)
    );
}

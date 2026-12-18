#![allow(dead_code)]

//! Constants used only by the integration tests.

/// Config fixture with only the required fields, so defaults apply.
pub const CONFIG_MINIMAL_YAML: &str = include_str!("../data/config_minimal.yaml");
/// Config fixture overriding every field.
pub const CONFIG_VALID_YAML: &str = include_str!("../data/config_valid.yaml");
/// Config fixture declaring subject and native service metadata.
pub const CONFIG_METADATA_YAML: &str = include_str!("../data/config_metadata.yaml");
/// Config fixture declaring metadata on a native service only.
pub const CONFIG_NATIVE_SERVICE_METADATA_YAML: &str =
    include_str!("../data/config_native_service_metadata.yaml");
/// Config fixture with an empty subject metadata key.
pub const CONFIG_METADATA_EMPTY_KEY_YAML: &str =
    include_str!("../data/config_metadata_empty_key.yaml");
/// Config fixture with a whitespace-only native service metadata key.
pub const CONFIG_NATIVE_SERVICE_METADATA_EMPTY_KEY_YAML: &str =
    include_str!("../data/config_native_service_metadata_empty_key.yaml");
/// Config fixture with a field outside the schema.
pub const CONFIG_UNKNOWN_FIELD_YAML: &str = include_str!("../data/config_unknown_field.yaml");
/// Config fixture with a format version the agent does not accept.
pub const CONFIG_FORMAT_MISMATCH_YAML: &str = include_str!("../data/config_format_mismatch.yaml");
/// Config fixture whose heartbeat interval is zero.
pub const CONFIG_ZERO_HEARTBEAT_YAML: &str = include_str!("../data/config_zero_heartbeat.yaml");
/// Config fixture whose snapshot interval is zero.
pub const CONFIG_ZERO_SNAPSHOT_YAML: &str = include_str!("../data/config_zero_snapshot.yaml");
/// Config fixture whose field has the wrong type.
pub const CONFIG_PARSE_ERROR_YAML: &str = include_str!("../data/config_parse_error.yaml");
/// Config fixture without the required format field.
pub const CONFIG_MISSING_FORMAT_YAML: &str = include_str!("../data/config_missing_format.yaml");
/// Config fixture without the required server URL field.
pub const CONFIG_MISSING_SERVER_URL_YAML: &str =
    include_str!("../data/config_missing_server_url.yaml");
/// Config fixture whose server URL is malformed.
pub const CONFIG_BAD_SERVER_URL_YAML: &str = include_str!("../data/config_bad_server_url.yaml");
/// Config fixture whose subject name is whitespace-only.
pub const CONFIG_EMPTY_NAME_YAML: &str = include_str!("../data/config_empty_name.yaml");
/// Config fixture whose native service name is whitespace-only.
pub const CONFIG_EMPTY_NATIVE_SERVICE_NAME_YAML: &str =
    include_str!("../data/config_empty_native_service_name.yaml");
/// Config fixture with duplicate native service names.
pub const CONFIG_DUPLICATE_NATIVE_SERVICE_NAMES_YAML: &str =
    include_str!("../data/config_duplicate_native_service_names.yaml");
/// Config fixture with an invalid subject label key.
pub const CONFIG_BAD_SUBJECT_LABEL_KEY_YAML: &str =
    include_str!("../data/config_bad_subject_label_key.yaml");
/// Config fixture with an invalid native service label key.
pub const CONFIG_BAD_NATIVE_SERVICE_LABEL_KEY_YAML: &str =
    include_str!("../data/config_bad_native_service_label_key.yaml");
/// Config fixture with a Docker collector and a configured socket.
pub const CONFIG_COLLECTORS_DOCKER_YAML: &str =
    include_str!("../data/config_collectors_docker.yaml");
/// Config fixture with a Docker collector and no socket.
pub const CONFIG_COLLECTORS_DOCKER_DEFAULT_SOCKET_YAML: &str =
    include_str!("../data/config_collectors_docker_default_socket.yaml");
/// Config fixture with an unknown field inside a collector entry.
pub const CONFIG_COLLECTOR_UNKNOWN_FIELD_YAML: &str =
    include_str!("../data/config_collector_unknown_field.yaml");
/// Synthetic example config committed with the crate.
pub const EXAMPLE_CONFIG_YAML: &str = include_str!("../../config.example.yaml");

/// Server URL used by fixtures with default settings.
pub const SYNTHETIC_SERVER_URL: &str = "https://otti.example.test";
/// Server URL that the valid config fixture sets.
pub const TEST_SERVER_URL: &str = "https://otti.example.test:8443";
/// Agent name that the valid and example config fixtures set.
pub const TEST_AGENT_NAME: &str = "host-a";
/// State directory that the valid config fixture sets.
pub const TEST_STATE_DIRECTORY: &str = "/var/lib/otti-agent-test";
/// State directory that the example config sets.
pub const EXAMPLE_STATE_DIRECTORY: &str = "/var/lib/otti-agent";
/// Join token that the valid config fixture sets.
pub const TEST_JOIN_TOKEN: &str = "otti_22222222222222222222222222222222_2222222222222222222222222222222222222222222222222222222222222222";
/// Route host label key used by config fixtures.
pub const TEST_LABEL_KEY: &str = "io.otti.route.web.host";
/// Route host label value that the config fixtures set on the subject.
pub const TEST_LABEL_VALUE: &str = "app.example.test";
/// Route via label key used by config fixtures.
pub const TEST_ROUTE_VIA_KEY: &str = "io.otti.route.web.via";
/// Route via label value that the config fixtures set on the subject.
pub const TEST_ROUTE_VIA_VALUE: &str = "ext:host-a/backup-agent";
/// Dependency label key used by config fixtures on native services.
pub const TEST_NATIVE_SERVICE_LABEL_KEY: &str = "io.otti.depends_on";
/// Dependency label value that the config fixtures set on a native service.
pub const TEST_NATIVE_SERVICE_LABEL_VALUE: &str = "host:host-a";
/// Socket path configured for the Docker collector in config fixtures.
pub const TEST_DOCKER_SOCKET_PATH: &str = "/run/otti-docker-test.sock";
/// Native service name used by the example config and native service tests.
pub const TEST_NATIVE_SERVICE_NAME: &str = "backup-agent";
/// Second native service name used by the valid config fixture.
pub const SECOND_TEST_NATIVE_SERVICE_NAME: &str = "tunnel";
/// Names of native services in the valid config fixture.
pub const TEST_NATIVE_SERVICE_NAMES: [&str; 2] =
    [TEST_NATIVE_SERVICE_NAME, SECOND_TEST_NATIVE_SERVICE_NAME];
/// Heartbeat interval that the valid config fixture sets, in seconds.
pub const TEST_HEARTBEAT_INTERVAL_SECONDS: u32 = 30;
/// Snapshot interval that the valid config fixture sets, in seconds.
pub const TEST_SNAPSHOT_INTERVAL_SECONDS: u32 = 600;
/// Config format value the mismatch fixture uses.
pub const UNSUPPORTED_CONFIG_FORMAT: u32 = 2;
/// Subject metadata key declared by metadata config fixtures.
pub const TEST_SUBJECT_METADATA_KEY: &str = "role";
/// Subject metadata value declared by metadata config fixtures.
pub const TEST_SUBJECT_METADATA_VALUE: &str = "synthetic-hypervisor";
/// Second subject metadata key declared by metadata config fixtures.
pub const TEST_SUBJECT_METADATA_ENVIRONMENT_KEY: &str = "environment";
/// Second subject metadata value declared by metadata config fixtures.
pub const TEST_SUBJECT_METADATA_ENVIRONMENT_VALUE: &str = "test";
/// Native service metadata key declared by metadata config fixtures.
pub const TEST_NATIVE_SERVICE_METADATA_KEY: &str = "tier";
/// Native service metadata value declared by metadata config fixtures.
pub const TEST_NATIVE_SERVICE_METADATA_VALUE: &str = "synthetic-core";
/// Empty metadata key rejected by metadata config fixtures.
pub const TEST_EMPTY_METADATA_KEY: &str = "";
/// Whitespace-only metadata key rejected by metadata config fixtures.
pub const TEST_WHITESPACE_METADATA_KEY: &str = "   ";
/// Declared platform value that must lose to producer metadata.
pub const TEST_DECLARED_PLATFORM_OVERRIDE: &str = "declared-platform-loses";
/// Config file name used for a path that does not exist.
pub const MISSING_CONFIG_FILE_NAME: &str = "missing-agent.yaml";
/// Instance identifier used by snapshot and loop tests.
pub const TEST_INSTANCE_ID: &str = "6f1c2c1e-0000-4000-8000-000000000001";

/// Path of the committed agent config schema, relative to the crate root.
pub const AGENT_SCHEMA_FILE_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/config.schema.json");
/// Environment variable that lets the drift test rewrite `config.schema.json`.
pub const AGENT_SCHEMA_UPDATE_ENVIRONMENT_VARIABLE: &str = "OTTI_UPDATE_AGENT_SCHEMA";

/// Program name used in CLI parsing tests.
pub const CLI_BINARY_NAME: &str = "otti-agent";
/// Flag name used in CLI parsing tests for the config path.
pub const CLI_CONFIG_FLAG: &str = "--config";
/// Config path passed in CLI parsing tests.
pub const CLI_CONFIG_FILE_NAME: &str = "agent.yaml";

/// Machine ID fixture with a valid value and trailing newline.
pub const MACHINE_ID_VALID_FIXTURE: &str = include_str!("../data/machine_id_valid.txt");
/// Machine ID value without the fixture's trailing newline.
pub const MACHINE_ID_VALID: &str = "0123456789abcdef0123456789abcdef";
/// Machine ID fixture with systemd's uninitialized placeholder.
pub const MACHINE_ID_UNINITIALIZED_FIXTURE: &str =
    include_str!("../data/machine_id_uninitialized.txt");
/// Machine ID fixture containing only a newline.
pub const MACHINE_ID_EMPTY_FIXTURE: &str = include_str!("../data/machine_id_empty.txt");
/// `ioreg` fixture carrying a synthetic IOPlatformUUID.
pub const IOREG_PLATFORM_UUID_FIXTURE: &str = include_str!("../data/ioreg_platform_uuid.txt");
/// `ioreg` fixture without an IOPlatformUUID property.
pub const IOREG_MISSING_PLATFORM_UUID_FIXTURE: &str =
    include_str!("../data/ioreg_missing_platform_uuid.txt");
/// IOPlatformUUID value in the `ioreg` fixture.
pub const IOREG_PLATFORM_UUID_VALUE: &str = "a1b2c3d4-e5f6-4a5b-8c9d-0e1f2a3b4c5d";
/// SMBIOS product UUID fixture.
pub const PRODUCT_UUID_FIXTURE: &str = include_str!("../data/product_uuid.txt");
/// SMBIOS product UUID placeholder fixture.
pub const PRODUCT_UUID_PLACEHOLDER_FIXTURE: &str =
    include_str!("../data/product_uuid_placeholder.txt");
/// SMBIOS UUID value in the product UUID fixture.
pub const TEST_SMBIOS_UUID: &str = "6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// First MAC address in the network interface fixtures.
pub const TEST_MAC_ADDRESS_ONE: &str = "02:00:00:aa:bb:01";
/// Second MAC address in the network interface fixtures.
pub const TEST_MAC_ADDRESS_TWO: &str = "02:00:00:aa:bb:02";
/// Loopback interface MAC address that parsers must ignore.
pub const TEST_LOOPBACK_MAC_ADDRESS: &str = "02:00:00:aa:bb:99";
/// Normalized MAC addresses expected from the network fixtures, sorted.
pub const EXPECTED_MAC_ADDRESSES: [&str; 2] = [TEST_MAC_ADDRESS_ONE, TEST_MAC_ADDRESS_TWO];
/// Virtual interface MAC addresses in the `ifconfig` fixture that parsers must ignore.
pub const IFCONFIG_VIRTUAL_MAC_ADDRESSES: [&str; 7] = [
    "02:00:00:aa:bb:10",
    "02:00:00:aa:bb:11",
    "02:00:00:aa:bb:12",
    "02:00:00:aa:bb:13",
    "02:00:00:aa:bb:14",
    "02:00:00:aa:bb:15",
    "02:00:00:aa:bb:1a",
];
/// Virtual interface MAC addresses in the Linux sysfs fixture that parsers must ignore.
pub const LINUX_SYSFS_VIRTUAL_MAC_ADDRESSES: [&str; 4] = [
    "02:00:00:aa:bb:16",
    "02:00:00:aa:bb:17",
    "02:00:00:aa:bb:18",
    "02:00:00:aa:bb:19",
];
/// Synthetic virtual interface directory added by the stability test.
pub const TEST_TEMP_VIRTUAL_INTERFACE_NAME: &str = "veth9999";
/// Synthetic virtual interface MAC address added by the stability test.
pub const TEST_TEMP_VIRTUAL_INTERFACE_MAC_ADDRESS: &str = "02:00:00:aa:bb:1f";
/// `ifconfig -a` fixture.
pub const IFCONFIG_FIXTURE: &str = include_str!("../data/ifconfig_a.txt");
/// Regular non-interface file present in the Linux sysfs network directory.
pub const LINUX_SYSFS_BONDING_MASTERS_FILE_NAME: &str = "bonding_masters";
/// Linux sysfs fixture directory.
pub const LINUX_SYSFS_FIXTURE_DIRECTORY: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/linux_sysfs");

/// Directory name created inside each state test's temporary directory.
pub const STATE_DIRECTORY_NAME: &str = "state";
/// Collect token used by state and join tests.
pub const TEST_COLLECT_TOKEN: &str = "otti_33333333333333333333333333333333_3333333333333333333333333333333333333333333333333333333333333333";
/// Reporter ID used by join fixtures.
pub const TEST_REPORTER_ID: &str = "0123456789abcdef0123456789abcdef";
/// Reporter ID in the mismatched join response fixture.
pub const MISMATCH_REPORTER_ID: &str = "fedcba9876543210fedcba9876543210";
/// Join request fixture.
pub const JOIN_REQUEST_JSON: &str = include_str!("../data/join_request.json");
/// Join response fixture.
pub const JOIN_RESPONSE_JSON: &str = include_str!("../data/join_response.json");
/// Mismatched join response fixture.
pub const JOIN_RESPONSE_MISMATCH_JSON: &str = include_str!("../data/join_response_mismatch.json");
/// Unauthorized RFC 9457 problem fixture.
pub const PROBLEM_UNAUTHORIZED_JSON: &str = include_str!("../data/problem_unauthorized.json");
/// Bad request RFC 9457 problem fixture.
pub const PROBLEM_BAD_REQUEST_JSON: &str = include_str!("../data/problem_bad_request.json");
/// Internal server error RFC 9457 problem fixture.
pub const PROBLEM_INTERNAL_JSON: &str = include_str!("../data/problem_internal.json");
/// Heartbeat reply fixture without `want_snapshot`.
pub const HEARTBEAT_REPLY_NO_SNAPSHOT_JSON: &str =
    include_str!("../data/heartbeat_reply_no_snapshot.json");
/// Heartbeat reply fixture with `want_snapshot`.
pub const HEARTBEAT_REPLY_WANT_SNAPSHOT_JSON: &str =
    include_str!("../data/heartbeat_reply_want_snapshot.json");

/// Bind address of the scripted test HTTP server.
pub const FAKE_SERVER_BIND_ADDRESS: &str = "127.0.0.1:0";
/// Prefix of an HTTP URL in test helpers.
pub const HTTP_SCHEME_PREFIX: &str = "http://";
/// Terminator of HTTP request headers.
pub const HTTP_HEADER_TERMINATOR: &[u8] = b"\r\n\r\n";
/// Lowercase prefix of the HTTP Content-Length request header.
pub const HTTP_CONTENT_LENGTH_HEADER_PREFIX: &str = "content-length:";
/// Separator between an HTTP header name and its value.
pub const HTTP_HEADER_NAME_VALUE_SEPARATOR: &str = ": ";
/// Synthetic collector failure message used by snapshot tests.
pub const SYNTHETIC_COLLECTOR_FAILURE: &str = "synthetic failure";
/// Synthetic API outage message used by agent loop tests.
pub const SYNTHETIC_OUTAGE_MESSAGE: &str = "synthetic outage";
/// Read timeout of the scripted test HTTP server, in milliseconds.
pub const HTTP_READ_TIMEOUT_MILLISECONDS: u64 = 500;
/// Poll interval of the scripted test HTTP server's nonblocking accept loop.
pub const SERVER_POLL_INTERVAL_MILLISECONDS: u64 = 2;
/// Buffer size for reading test HTTP requests, in bytes.
pub const HTTP_READ_BUFFER_BYTES: usize = 4096;
/// Raw HTTP response fixture for a successful join.
pub const HTTP_JOIN_OK_RESPONSE: &[u8] = include_bytes!("../data/http_join_ok.txt");
/// Raw HTTP response fixture for a join with a mismatched reporter ID.
pub const HTTP_JOIN_MISMATCH_RESPONSE: &[u8] = include_bytes!("../data/http_join_mismatch.txt");
/// Raw HTTP response fixture for an unauthorized request.
pub const HTTP_UNAUTHORIZED_RESPONSE: &[u8] = include_bytes!("../data/http_unauthorized.txt");
/// Raw HTTP response fixture for a bad request.
pub const HTTP_BAD_REQUEST_RESPONSE: &[u8] = include_bytes!("../data/http_bad_request.txt");
/// Raw HTTP response fixture for a transient server error.
pub const HTTP_INTERNAL_ERROR_RESPONSE: &[u8] = include_bytes!("../data/http_internal_error.txt");

/// HTTP status code of an unauthorized request, used by API error tests.
pub const HTTP_STATUS_UNAUTHORIZED: u16 = 401;
/// HTTP status code of a transient server error, used by API error tests.
pub const HTTP_STATUS_SERVICE_UNAVAILABLE: u16 = 503;
/// HTTP status code of a bad request, used by API error tests.
pub const HTTP_STATUS_BAD_REQUEST: u16 = 400;

/// Docker containers fixture covering Compose grouping and filtering.
pub const DOCKER_CONTAINERS_FIXTURE_JSON: &str = include_str!("../data/docker_containers.json");
/// Compose project name used by Docker fixtures.
pub const TEST_COMPOSE_PROJECT: &str = "app";
/// Compose service name used by Docker fixtures.
pub const TEST_COMPOSE_SERVICE_WEB: &str = "web";
/// Second Compose service name used by Docker fixtures.
pub const TEST_COMPOSE_SERVICE_DB: &str = "db";
/// Stopped Compose service name used by Docker fixtures.
pub const TEST_COMPOSE_SERVICE_WORKER: &str = "worker";
/// Service keys expected from the Docker containers fixture, sorted by node key.
pub const TEST_COMPOSE_SERVICE_NAMES: [&str; 3] = [
    TEST_COMPOSE_SERVICE_DB,
    TEST_COMPOSE_SERVICE_WEB,
    TEST_COMPOSE_SERVICE_WORKER,
];
/// One-off container ID in the Docker containers fixture.
pub const TEST_DOCKER_ONE_OFF_CONTAINER_ID: &str =
    "6000000000000000000000000000000000000000000000000000000000000006";
/// Non-Compose container ID in the Docker containers fixture.
pub const TEST_DOCKER_PLAIN_CONTAINER_ID: &str =
    "7000000000000000000000000000000000000000000000000000000000000007";
/// Image of the lowest-ID web container, which the service reports.
pub const TEST_DOCKER_WEB_IMAGE: &str = "registry.example.test/app/web:1.2";
/// Database image in the Docker containers fixture.
pub const TEST_DOCKER_DB_IMAGE: &str = "registry.example.test/app/db:16";
/// Worker image in the Docker containers fixture.
pub const TEST_DOCKER_WORKER_IMAGE: &str = "registry.example.test/app/worker:1.0";
/// Dependencies label value on the web service in the fixture.
pub const TEST_DOCKER_WEB_DEPENDS_ON: &str = "db:service_healthy:true";
/// Multiple dependencies label value with whitespace for parser tests.
pub const TEST_DOCKER_DEPENDS_ON_MULTI: &str = "db:service_healthy:true, cache:service_started";
/// Unsorted dependency label value with a repeated sibling service.
pub const TEST_DOCKER_DEPENDS_ON_UNSORTED_DUPLICATE: &str =
    "cache:service_started, db:service_healthy:true, cache:service_started";
/// Expected sorted sibling service names parsed from dependency labels.
pub const TEST_DOCKER_DEPENDS_ON_SERVICES: [&str; 2] = ["cache", TEST_COMPOSE_SERVICE_DB];
/// Route host label key on the db fixture container.
pub const TEST_DOCKER_DB_ROUTE_HOST_KEY: &str = "io.otti.route.db.host";
/// Route host label value of the db fixture container.
pub const TEST_DOCKER_DB_ROUTE_HOST_VALUE: &str = "db.example.test";
/// Non-Otti label key in the Docker containers fixture.
pub const TEST_DOCKER_IGNORED_LABEL_KEY: &str = "org.example.owner";
/// Container event actions that should request a rescan.
pub const TEST_DOCKER_RESYNC_ACTIONS: [&str; 9] = [
    "create", "start", "stop", "die", "destroy", "rename", "update", "pause", "unpause",
];
/// Container event action that should not request a rescan.
pub const TEST_DOCKER_NON_RESYNC_ACTION: &str = "exec_start";
/// Initial label value returned by the rescan test collector.
pub const TEST_RESCAN_INITIAL_LABEL_VALUE: &str = "initial.example.test";
/// Changed label value returned by the rescan test collector.
pub const TEST_RESCAN_CHANGED_LABEL_VALUE: &str = "changed.example.test";

/// File name of a Docker socket that does not exist in tests.
pub const MISSING_DOCKER_SOCKET_FILE_NAME: &str = "missing-docker.sock";
/// Maximum wait for a Docker event watcher task to stop, in milliseconds.
pub const DOCKER_WATCHER_SHUTDOWN_TIMEOUT_MILLISECONDS: u64 = 1000;
/// Maximum wait for a prompt agent loop shutdown in a test, in milliseconds.
pub const AGENT_LOOP_PROMPT_TIMEOUT_MILLISECONDS: u64 = 1000;
/// Maximum wait for a full agent loop test to finish, in milliseconds.
pub const AGENT_LOOP_TIMEOUT_MILLISECONDS: u64 = 5000;
/// Wait used to observe any late detached task send after shutdown, in milliseconds.
pub const TEST_LATE_TASK_OBSERVATION_MILLISECONDS: u64 = 50;
/// Short heartbeat interval used by agent loop responsiveness tests, in seconds.
pub const TEST_SHORT_HEARTBEAT_INTERVAL_SECONDS: u32 = 1;

/// Custom `vmrun` path that the collector config fixtures set.
pub const TEST_VMRUN_PATH: &str = "/opt/otti-test/vmrun";

/// Config fixture with two VMware Fusion collector entries.
pub const CONFIG_DUPLICATE_FUSION_COLLECTORS_YAML: &str =
    include_str!("../data/config_duplicate_fusion_collectors.yaml");

/// Shell program used by `SystemVmrunRunner` integration tests.
pub const FUSION_TEST_SHELL_PROGRAM: &str = "/bin/sh";
/// Flag that passes a command string to [`FUSION_TEST_SHELL_PROGRAM`].
pub const FUSION_TEST_SHELL_COMMAND_FLAG: &str = "-c";
/// Shell script that prints a line and exits with a non-zero status.
pub const FUSION_TEST_VMRUN_FAILURE_SCRIPT: &str = "printf 'vmrun failure output\\n'; exit 3";
/// Stdout printed by [`FUSION_TEST_VMRUN_FAILURE_SCRIPT`].
pub const FUSION_TEST_VMRUN_FAILURE_STDOUT: &str = "vmrun failure output";
/// Exit code text reported for [`FUSION_TEST_VMRUN_FAILURE_SCRIPT`].
pub const FUSION_TEST_VMRUN_FAILURE_EXIT_CODE: &str = "3";
/// Program path that does not exist on test machines.
pub const FUSION_TEST_MISSING_PROGRAM_PATH: &str = "/nonexistent/otti-test/vmrun";

/// Directory holding synthetic VMware Fusion test fixtures.
pub const FUSION_FIXTURE_DIRECTORY: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/fusion");

/// Placeholder in the vmrun list fixture replaced with a VMX directory path.
pub const FUSION_VMX_DIRECTORY_PLACEHOLDER: &str = "{{VMX_DIRECTORY}}";

/// First synthetic Fusion VMX fixture file name.
pub const FUSION_VMX_FILE_A1: &str = "vm-a1.vmx";

/// Second synthetic Fusion VMX fixture file name.
pub const FUSION_VMX_FILE_A2: &str = "vm-a2.vmx";

/// Third synthetic Fusion VMX fixture file name.
pub const FUSION_VMX_FILE_A3: &str = "vm-a3.vmx";

/// Fusion VMX fixture file name covering MAC fallback.
pub const FUSION_VMX_FILE_MAC_FALLBACK: &str = "vm-mac-fallback.vmx";

/// Fusion VMX fixture file name with uppercase keys and escaped display name.
pub const FUSION_VMX_FILE_UPPERCASE_ESCAPED: &str = "vm-uppercase-escaped.vmx";

/// Fusion VMX fixture file name with invalid display name escapes.
pub const FUSION_VMX_FILE_LITERAL_ESCAPES: &str = "vm-literal-escapes.vmx";

/// Fusion VMX fixture file name with a non-UTF-8 display name escape.
pub const FUSION_VMX_FILE_INVALID_UTF8_ESCAPE: &str = "vm-invalid-utf8-escape.vmx";

/// Fusion VMX fixture file name with a duplicate display name.
pub const FUSION_VMX_FILE_DUPLICATE_NAME: &str = "vm-duplicate-name.vmx";

/// Fusion VMX fixture file name with CRLF line endings.
pub const FUSION_VMX_FILE_CRLF: &str = "vm-crlf.vmx";

/// Missing Fusion VMX fixture file name.
pub const FUSION_MISSING_VMX_FILE: &str = "vm-missing.vmx";

/// Display name of the first synthetic Fusion VM.
pub const FUSION_VM_NAME_A1: &str = "vm-a1";

/// Display name of the second synthetic Fusion VM.
pub const FUSION_VM_NAME_A2: &str = "vm-a2";

/// Fallback file-stem name of the third synthetic Fusion VM.
pub const FUSION_VM_NAME_A3: &str = "vm-a3";

/// Display name of the MAC fallback Fusion VM fixture.
pub const FUSION_VM_NAME_MAC_FALLBACK: &str = "vm-mac-fallback";

/// Decoded display name of the uppercase escaped Fusion VM fixture.
pub const FUSION_ESCAPED_VM_NAME: &str = "vm\"quoted\" é";

/// Literal display name kept from invalid escapes in the Fusion VM fixture.
pub const FUSION_LITERAL_VM_NAME: &str = "vm|GG|2G|2|";

/// Raw display name kept when Fusion VM escapes decode to non-UTF-8 bytes.
pub const FUSION_INVALID_UTF8_VM_NAME: &str = "vm|FFname";

/// Display name of the CRLF Fusion VM fixture.
pub const FUSION_VM_NAME_CRLF: &str = "vm-crlf";

/// Path with spaces listed by the CRLF-safe vmrun list fixture.
pub const FUSION_VMX_PATH_WITH_SPACES: &str = "/synthetic/vms/My Virtual Machine.vmx";

/// Path with an uppercase `.VMX` extension listed by the vmrun list fixture.
pub const FUSION_VMX_PATH_UPPERCASE_EXTENSION: &str = "/synthetic/vms/vm-a1.VMX";

/// Temporary VMX file name for the first duplicate-name VM.
pub const FUSION_DUPLICATE_VMX_FILE_ONE: &str = "vm-one.vmx";

/// Temporary VMX file name for the second duplicate-name VM.
pub const FUSION_DUPLICATE_VMX_FILE_TWO: &str = "vm-two.vmx";

/// `vmrun -T fusion list` fixture with two running VMs.
pub const FUSION_VMRUN_LIST_FIXTURE: &str = include_str!("../data/fusion/vmrun_list.txt");

/// `vmrun -T fusion list` fixture with CRLF line endings.
pub const FUSION_VMRUN_LIST_CRLF_FIXTURE: &str = include_str!("../data/fusion/vmrun_list_crlf.txt");

/// `vmrun -T fusion list` fixture listing a path with spaces.
pub const FUSION_VMRUN_LIST_SPACES_FIXTURE: &str =
    include_str!("../data/fusion/vmrun_list_spaces.txt");

/// `vmrun -T fusion list` fixture listing an uppercase `.VMX` path.
pub const FUSION_VMRUN_LIST_UPPERCASE_EXTENSION_FIXTURE: &str =
    include_str!("../data/fusion/vmrun_list_uppercase_extension.txt");

/// `vmrun -T fusion list` fixture whose count mismatches its listed paths.
pub const FUSION_VMRUN_LIST_COUNT_MISMATCH_FIXTURE: &str =
    include_str!("../data/fusion/vmrun_list_count_mismatch.txt");

/// `vmrun -T fusion list` fixture listing a non-VMX path.
pub const FUSION_VMRUN_LIST_NOT_VMX_FIXTURE: &str =
    include_str!("../data/fusion/vmrun_list_not_vmx.txt");

/// `vmrun -T fusion list` fixture listing two duplicate-name VMX files.
pub const FUSION_VMRUN_LIST_DUPLICATE_NAMES_FIXTURE: &str =
    include_str!("../data/fusion/vmrun_list_duplicate_names.txt");

/// `vmrun -T fusion list` fixture reporting zero running VMs.
pub const FUSION_VMRUN_LIST_ZERO_FIXTURE: &str = include_str!("../data/fusion/vmrun_list_zero.txt");

/// `vmrun -T fusion list` fixture with a malformed header.
pub const FUSION_VMRUN_LIST_MALFORMED_FIXTURE: &str =
    include_str!("../data/fusion/vmrun_list_malformed.txt");

/// Empty `vmrun -T fusion list` output fixture.
pub const FUSION_VMRUN_LIST_EMPTY_FIXTURE: &str =
    include_str!("../data/fusion/vmrun_list_empty.txt");

/// `vmrun -T fusion list` fixture listing an unreadable VMX path.
pub const FUSION_VMRUN_LIST_MISSING_VMX_FIXTURE: &str =
    include_str!("../data/fusion/vmrun_list_missing_vmx.txt");

/// Fully populated synthetic Fusion VMX fixture.
pub const FUSION_VMX_A1: &str = include_str!("../data/fusion/vm-a1.vmx");

/// Synthetic Fusion VMX fixture with an invalid SMBIOS UUID.
pub const FUSION_VMX_A2: &str = include_str!("../data/fusion/vm-a2.vmx");

/// Synthetic Fusion VMX fixture without a display name or SMBIOS UUID.
pub const FUSION_VMX_A3: &str = include_str!("../data/fusion/vm-a3.vmx");

/// Synthetic Fusion VMX fixture covering valid and invalid MAC fallback.
pub const FUSION_VMX_MAC_FALLBACK: &str = include_str!("../data/fusion/vm-mac-fallback.vmx");

/// Synthetic Fusion VMX fixture with uppercase keys and escaped display name.
pub const FUSION_VMX_UPPERCASE_ESCAPED: &str =
    include_str!("../data/fusion/vm-uppercase-escaped.vmx");

/// Synthetic Fusion VMX fixture with invalid escapes in its display name.
pub const FUSION_VMX_LITERAL_ESCAPES: &str = include_str!("../data/fusion/vm-literal-escapes.vmx");

/// Synthetic Fusion VMX fixture whose display name escapes to non-UTF-8 bytes.
pub const FUSION_VMX_INVALID_UTF8_ESCAPE: &str =
    include_str!("../data/fusion/vm-invalid-utf8-escape.vmx");

/// Synthetic Fusion VMX fixture with a duplicate display name.
pub const FUSION_VMX_DUPLICATE_NAME: &str = include_str!("../data/fusion/vm-duplicate-name.vmx");

/// Synthetic Fusion VMX fixture with CRLF line endings.
pub const FUSION_VMX_CRLF: &str = include_str!("../data/fusion/vm-crlf.vmx");

/// Canonical UUID expected from the SMBIOS UUID in the Fusion VMX fixtures.
pub const TEST_FUSION_UUID_CANONICAL: &str = "33221100-5544-7766-8899-aabbccddeeff";

/// Malformed UUID text used by Fusion fixtures.
pub const TEST_FUSION_UUID_INVALID: &str = "not-a-uuid";

/// All-zero raw SMBIOS wire-order UUID text.
pub const TEST_FUSION_UUID_NIL_RAW: &str = "00 00 00 00 00 00 00 00-00 00 00 00 00 00 00 00";

/// Third synthetic MAC address used by Fusion fixtures.
pub const TEST_MAC_ADDRESS_THREE: &str = "02:00:00:aa:bb:03";

/// Fourth synthetic MAC address used by Fusion fixtures.
pub const TEST_MAC_ADDRESS_FOUR: &str = "02:00:00:aa:bb:04";

/// Fifth synthetic MAC address used by Fusion fixtures.
pub const TEST_MAC_ADDRESS_FIVE: &str = "02:00:00:aa:bb:05";

/// Sixth synthetic MAC address used by Fusion fixtures.
pub const TEST_MAC_ADDRESS_SIX: &str = "02:00:00:aa:bb:06";

/// Config fixture with an unknown field inside a Fusion collector entry.
pub const CONFIG_COLLECTOR_FUSION_UNKNOWN_FIELD_YAML: &str =
    include_str!("../data/config_collector_fusion_unknown_field.yaml");

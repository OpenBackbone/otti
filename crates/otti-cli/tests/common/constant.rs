#![allow(dead_code)]

//! Constants used only by the integration tests.

use otti_cli::constant::{
    DISCOVER_SOURCE_DNS_RESOLVERS, DISCOVER_SOURCE_IPV4_DEFAULT_GATEWAYS,
    DISCOVER_SOURCE_IPV4_NEIGHBOURS, DISCOVER_SOURCE_IPV6_DEFAULT_GATEWAYS,
    DISCOVER_SOURCE_IPV6_NEIGHBOURS, PATH_CURRENT_DIRECTORY, PATH_PARENT_DIRECTORY,
};

/// Node lookup response fixture with one matching node.
pub const NODE_LOOKUP_JSON: &str = include_str!("../data/node_lookup.json");
/// Impact response fixture with one affected node.
pub const IMPACT_JSON: &str = include_str!("../data/impact.json");
/// Graph response fixture with one node.
pub const GRAPH_JSON: &str = include_str!("../data/graph.json");
/// Join-token creation response fixture.
pub const JOIN_TOKEN_RESPONSE_JSON: &str = include_str!("../data/join_token_response.json");
/// Unauthorized RFC 9457 problem fixture.
pub const PROBLEM_UNAUTHORIZED_JSON: &str = include_str!("../data/problem_unauthorized.json");
/// Impact root not found RFC 9457 problem fixture.
pub const PROBLEM_IMPACT_NOT_FOUND_JSON: &str =
    include_str!("../data/problem_impact_not_found.json");
/// Ambiguous impact root RFC 9457 problem fixture.
pub const PROBLEM_IMPACT_AMBIGUOUS_JSON: &str =
    include_str!("../data/problem_impact_ambiguous.json");
/// Internal server error RFC 9457 problem fixture.
pub const PROBLEM_INTERNAL_JSON: &str = include_str!("../data/problem_internal.json");
/// Contents of the synthetic admin token fixture file, including its newline.
pub const ADMIN_TOKEN_FILE_CONTENT: &str = include_str!("../data/admin_token.txt");
/// Contents of a whitespace-only token fixture file.
pub const EMPTY_TOKEN_FILE_CONTENT: &str = include_str!("../data/empty_token.txt");
/// Contents of a token fixture file with an embedded newline.
pub const MULTILINE_TOKEN_FILE_CONTENT: &str = include_str!("../data/multiline_token.txt");
/// Body text that is not an RFC 9457 problem.
pub const NOT_A_PROBLEM_TEXT: &str = include_str!("../data/not_a_problem.txt");
/// Large body text that is not an RFC 9457 problem.
pub const NOT_A_PROBLEM_LARGE_TEXT: &str = include_str!("../data/not_a_problem_large.txt");

/// Raw HTTP response fixture for a successful node lookup.
pub const HTTP_NODE_LOOKUP_OK_RESPONSE: &[u8] = include_bytes!("../data/http_node_lookup_ok.txt");
/// Raw HTTP response fixture for an empty node lookup.
pub const HTTP_NODE_LOOKUP_EMPTY_RESPONSE: &[u8] =
    include_bytes!("../data/http_node_lookup_empty.txt");
/// Raw HTTP response fixture for a successful impact computation.
pub const HTTP_IMPACT_OK_RESPONSE: &[u8] = include_bytes!("../data/http_impact_ok.txt");
/// Raw HTTP response fixture for a successful graph read.
pub const HTTP_GRAPH_OK_RESPONSE: &[u8] = include_bytes!("../data/http_graph_ok.txt");
/// Raw HTTP response fixture for a successful join-token creation.
pub const HTTP_JOIN_TOKEN_OK_RESPONSE: &[u8] = include_bytes!("../data/http_join_token_ok.txt");
/// Raw HTTP response fixture for an impact root not found problem.
pub const HTTP_IMPACT_NOT_FOUND_RESPONSE: &[u8] =
    include_bytes!("../data/http_impact_not_found.txt");
/// Raw HTTP response fixture for an ambiguous impact root problem.
pub const HTTP_IMPACT_AMBIGUOUS_RESPONSE: &[u8] =
    include_bytes!("../data/http_impact_ambiguous.txt");
/// Raw HTTP response fixture for an unauthorized problem.
pub const HTTP_UNAUTHORIZED_RESPONSE: &[u8] = include_bytes!("../data/http_unauthorized.txt");
/// Raw HTTP response fixture for an internal server error problem.
pub const HTTP_INTERNAL_ERROR_RESPONSE: &[u8] = include_bytes!("../data/http_internal_error.txt");
/// Raw HTTP redirect response fixture with a location placeholder.
pub const HTTP_REDIRECT_RESPONSE_TEMPLATE: &str = include_str!("../data/http_redirect.txt");
/// Placeholder in the redirect response fixture replaced with a target URL.
pub const HTTP_REDIRECT_LOCATION_PLACEHOLDER: &str = "{{LOCATION}}";
/// Label check response fixture with no violations.
pub const CHECK_RESPONSE_CLEAN_JSON: &str = include_str!("../data/check_response_clean.json");
/// Label check response fixture with one warning violation.
pub const CHECK_RESPONSE_WARNINGS_JSON: &str = include_str!("../data/check_response_warnings.json");
/// Label check response fixture with one error violation.
pub const CHECK_RESPONSE_ERRORS_JSON: &str = include_str!("../data/check_response_errors.json");
/// Flat YAML candidate label fixture.
pub const CHECK_LABELS_FLAT_YAML: &str = include_str!("../data/check_labels_flat.yaml");
/// Flat JSON candidate label fixture.
pub const CHECK_LABELS_FLAT_JSON: &str = include_str!("../data/check_labels_flat.json");
/// Candidate label fixture that is a list instead of a map.
pub const CHECK_LABELS_NOT_A_MAP_YAML: &str = include_str!("../data/check_labels_not_a_map.yaml");
/// Malformed YAML candidate label fixture.
pub const CHECK_LABELS_MALFORMED_YAML: &str = include_str!("../data/check_labels_malformed.yaml");
/// Raw HTTP response fixture for a clean label check.
pub const HTTP_CHECK_OK_CLEAN_RESPONSE: &[u8] = include_bytes!("../data/http_check_ok_clean.txt");
/// Raw HTTP response fixture for a label check with a warning.
pub const HTTP_CHECK_OK_WARNINGS_RESPONSE: &[u8] =
    include_bytes!("../data/http_check_ok_warnings.txt");
/// Raw HTTP response fixture for a label check with an error.
pub const HTTP_CHECK_OK_ERRORS_RESPONSE: &[u8] = include_bytes!("../data/http_check_ok_errors.txt");

/// Synthetic admin token stored in the token file fixture.
pub const TEST_ADMIN_TOKEN: &str = "otti_44444444444444444444444444444444_4444444444444444444444444444444444444444444444444444444444444444";
/// Synthetic server URL used by configuration tests.
pub const TEST_SERVER_URL: &str = "https://otti.example.test";
/// Synthetic server URL used by environment resolution tests.
pub const ENVIRONMENT_SERVER_URL: &str = "https://otti-environment.example.test";
/// Synthetic server URL with an unsupported scheme.
pub const UNSUPPORTED_SCHEME_SERVER_URL: &str = "ftp://otti.example.test";
/// Synthetic server URL stored in the CLI config file fixture.
pub const CONFIG_SERVER_URL: &str = "https://otti-config.example.test";
/// Token file name stored relative to the config file in the config fixture.
pub const CONFIG_RELATIVE_TOKEN_FILE_NAME: &str = "config-admin.token";
/// Absolute token path stored in the config file fixture.
pub const CONFIG_ABSOLUTE_TOKEN_PATH: &str = "/var/lib/otti-cli-test/config-admin.token";
/// Config file format version the CLI does not support.
pub const UNSUPPORTED_CONFIG_FORMAT: u32 = 2;
/// Config directory name used by connect tests.
pub const CONNECT_CONFIG_DIRECTORY_NAME: &str = "config";
/// Config file path relative to a config root used by connect tests.
pub const CONNECT_CONFIG_RELATIVE_PATH: &str = "config/config.yaml";
/// Key of the format field in the CLI config YAML.
pub const CONFIG_FORMAT_KEY: &str = "format";
/// Key of the server field in the CLI config YAML.
pub const CONFIG_SERVER_KEY: &str = "server";
/// Key of the token file field in the CLI config YAML.
pub const CONFIG_TOKEN_FILE_KEY: &str = "token_file";
/// Synthetic server base path used by endpoint joining tests.
pub const TEST_SERVER_BASE_PATH: &str = "/otti";
/// Query value requiring percent-encoding in request tests.
pub const ENCODED_QUERY_VALUE: &str = "host a/db";
/// Expected encoded query value in request tests.
pub const ENCODED_QUERY_VALUE_ENCODED: &str = "host+a%2Fdb";
/// Token file name used by flag resolution tests.
pub const ALTERNATE_TOKEN_FILE_NAME: &str = "custom-admin.token";
/// Token file name that does not exist in missing-file tests.
pub const MISSING_TOKEN_FILE_NAME: &str = "missing-admin.token";
/// Valid CLI config file fixture with a relative token file.
pub const CONFIG_VALID_YAML: &str = include_str!("../data/config_valid.yaml");
/// CLI config file fixture with an absolute token file path.
pub const CONFIG_ABSOLUTE_TOKEN_YAML: &str = include_str!("../data/config_absolute_token.yaml");
/// CLI config file fixture with a server and no token file.
pub const CONFIG_SERVER_ONLY_YAML: &str = include_str!("../data/config_server_only.yaml");
/// CLI config file fixture with neither a server nor a token file.
pub const CONFIG_NO_CONNECTION_YAML: &str = include_str!("../data/config_no_connection.yaml");
/// CLI config file fixture with an unsupported format version.
pub const CONFIG_FORMAT_MISMATCH_YAML: &str = include_str!("../data/config_format_mismatch.yaml");
/// CLI config file fixture with an unknown field.
pub const CONFIG_UNKNOWN_FIELD_YAML: &str = include_str!("../data/config_unknown_field.yaml");
/// CLI config file fixture with an unsupported server URL scheme.
pub const CONFIG_BAD_SERVER_URL_YAML: &str = include_str!("../data/config_bad_server_url.yaml");
/// Meta response fixture with API and server versions.
pub const META_JSON: &str = include_str!("../data/meta.json");
/// Raw HTTP response fixture for a successful meta read.
pub const HTTP_META_OK_RESPONSE: &[u8] = include_bytes!("../data/http_meta_ok.txt");
/// Join token value in the join-token response fixture.
pub const TEST_JOIN_TOKEN: &str = "otti_55555555555555555555555555555555_5555555555555555555555555555555555555555555555555555555555555555";

/// Public ID of the synthetic node in the node lookup fixture.
pub const TEST_NODE_PUBLIC_ID: &str = "host-a";
/// Query that matches the synthetic node.
pub const TEST_QUERY: &str = "host-a";
/// Metadata filter key used by CLI metadata tests.
pub const TEST_METADATA_KEY: &str = "role";
/// Metadata filter value used by CLI metadata tests.
pub const TEST_METADATA_VALUE: &str = "synthetic web";
/// One CLI metadata filter argument with a value needing URL encoding.
pub const TEST_METADATA_ARGUMENT: &str = "role=synthetic web";
/// URL-encoded metadata filter expected in request tests.
pub const ENCODED_METADATA_FILTER: &str = "metadata.role=synthetic+web";
/// Second metadata filter key used by CLI parsing tests.
pub const TEST_SECOND_METADATA_KEY: &str = "site";
/// Second metadata filter value used by CLI parsing tests.
pub const TEST_SECOND_METADATA_VALUE: &str = "hq";
/// Second metadata filter argument used by CLI parsing tests.
pub const TEST_SECOND_METADATA_ARGUMENT: &str = "site=hq";
/// Metadata filter argument whose value contains the key-value separator.
pub const TEST_METADATA_EQUALS_ARGUMENT: &str = "role=synthetic=web";
/// Value of the metadata filter argument containing a key-value separator.
pub const TEST_METADATA_EQUALS_VALUE: &str = "synthetic=web";
/// Graph metadata filter argument used by CLI tests.
pub const TEST_GRAPH_METADATA_ARGUMENT: &str = "tier=core edge";
/// URL-encoded graph metadata filter expected in request tests.
pub const ENCODED_GRAPH_METADATA_FILTER: &str = "metadata.tier=core+edge";
/// Metadata filter argument with an empty key.
pub const EMPTY_KEY_METADATA_ARGUMENT: &str = "=web";
/// Metadata filter argument with an empty value.
pub const EMPTY_VALUE_METADATA_ARGUMENT: &str = "role=";
/// Metadata filter argument with a whitespace-only key.
pub const WHITESPACE_KEY_METADATA_ARGUMENT: &str = "   =web";
/// Root query used by impact tests.
pub const TEST_ROOT: &str = "host-a/app/db";
/// Expected encoded root query in impact request tests.
pub const ENCODED_ROOT_VALUE: &str = "host-a%2Fapp%2Fdb";
/// Node ID of the affected node in the impact fixture.
pub const TEST_IMPACT_NODE_ID: &str = "node-2";
/// Join token lifetime used by join-token tests, in seconds.
pub const TEST_TTL_SECONDS: u32 = 60;
/// First candidate ID in the ambiguous impact problem fixture.
pub const TEST_CANDIDATE_ONE: &str = "candidate-a";
/// Second candidate ID in the ambiguous impact problem fixture.
pub const TEST_CANDIDATE_TWO: &str = "candidate-b";

/// Program flag selecting the server URL.
pub const CLI_SERVER_FLAG: &str = "--server";
/// Program flag selecting the token file path.
pub const CLI_TOKEN_FILE_FLAG: &str = "--token-file";
/// Token argument that the CLI must reject.
pub const CLI_TOKEN_FLAG: &str = "--token";
/// Program flag selecting JSON output.
pub const CLI_JSON_FLAG: &str = "--json";
/// Program flag supplying one metadata filter as `<key>=<value>`.
pub const CLI_METADATA_FLAG: &str = "--metadata";
/// Program flag selecting the join-token lifetime.
pub const CLI_TTL_SECONDS_FLAG: &str = "--ttl-seconds";
/// The `where` subcommand name.
pub const CLI_WHERE_COMMAND: &str = "where";
/// The `impact` subcommand name.
pub const CLI_IMPACT_COMMAND: &str = "impact";
/// The `graph` subcommand name.
pub const CLI_GRAPH_COMMAND: &str = "graph";
/// The `join-token` subcommand name.
pub const CLI_JOIN_TOKEN_COMMAND: &str = "join-token";
/// The `check` subcommand name.
pub const CLI_CHECK_COMMAND: &str = "check";
/// Program flag selecting the check host.
pub const CLI_HOST_FLAG: &str = "--host";
/// Program flag selecting the check group.
pub const CLI_GROUP_FLAG: &str = "--group";
/// Program flag selecting the candidate labels file.
pub const CLI_LABELS_FLAG: &str = "--labels";
/// Program flag supplying one candidate label.
pub const CLI_LABEL_FLAG: &str = "--label";
/// The `connect` subcommand name.
pub const CLI_CONNECT_COMMAND: &str = "connect";

/// Separator between an HTTP header name and its value.
pub const HTTP_HEADER_NAME_VALUE_SEPARATOR: &str = ": ";
/// Prefix of an HTTP GET request line.
pub const HTTP_GET_METHOD_PREFIX: &str = "GET ";
/// Prefix of an HTTP POST request line.
pub const HTTP_POST_METHOD_PREFIX: &str = "POST ";

/// HTTP status code of a temporary redirect response.
pub const HTTP_STATUS_TEMPORARY_REDIRECT: u16 = 307;
/// HTTP status code of an internal server error response.
pub const HTTP_STATUS_INTERNAL_SERVER_ERROR: u16 = 500;
/// HTTP status code of a service unavailable response.
pub const HTTP_STATUS_SERVICE_UNAVAILABLE: u16 = 503;

/// Synthetic username placed in connection error redaction tests.
pub const TEST_URL_USERNAME: &str = "synthetic-user";
/// Synthetic password placed in connection error redaction tests.
pub const TEST_URL_PASSWORD: &str = "synthetic-password";
/// Separator marking userinfo in a URL.
pub const URL_USERINFO_SEPARATOR: &str = "@";
/// Inventory fixture with only the required fields, so defaults apply.
pub const INVENTORY_MINIMAL_YAML: &str = include_str!("../data/inventory_minimal.yaml");
/// Inventory fixture overriding defaults and holding both transports.
pub const INVENTORY_VALID_YAML: &str = include_str!("../data/inventory_valid.yaml");
/// Inventory fixture with an unsupported format version.
pub const INVENTORY_FORMAT_MISMATCH_YAML: &str =
    include_str!("../data/inventory_format_mismatch.yaml");
/// Inventory fixture with a field outside the schema, such as a secret.
pub const INVENTORY_UNKNOWN_FIELD_YAML: &str = include_str!("../data/inventory_unknown_field.yaml");
/// Inventory fixture declaring device metadata.
pub const INVENTORY_METADATA_YAML: &str = include_str!("../data/inventory_metadata.yaml");
/// Inventory fixture with an empty metadata key.
pub const INVENTORY_METADATA_EMPTY_KEY_YAML: &str =
    include_str!("../data/inventory_metadata_empty_key.yaml");
/// Inventory fixture with a whitespace-only metadata key.
pub const INVENTORY_METADATA_WHITESPACE_KEY_YAML: &str =
    include_str!("../data/inventory_metadata_whitespace_key.yaml");
/// Inventory fixture with duplicate device names.
pub const INVENTORY_DUPLICATE_NAME_YAML: &str =
    include_str!("../data/inventory_duplicate_name.yaml");
/// Inventory fixture with a whitespace-only device name.
pub const INVENTORY_EMPTY_NAME_YAML: &str = include_str!("../data/inventory_empty_name.yaml");
/// Inventory fixture with an invalid label key.
pub const INVENTORY_BAD_LABEL_KEY_YAML: &str = include_str!("../data/inventory_bad_label_key.yaml");
/// Inventory fixture with a zero TTL.
pub const INVENTORY_ZERO_TTL_YAML: &str = include_str!("../data/inventory_zero_ttl.yaml");
/// Inventory fixture with an empty SSH destination.
pub const INVENTORY_EMPTY_DESTINATION_YAML: &str =
    include_str!("../data/inventory_empty_destination.yaml");
/// Inventory fixture with an empty ADB target.
pub const INVENTORY_EMPTY_TARGET_YAML: &str = include_str!("../data/inventory_empty_target.yaml");
/// Inventory fixture whose `devices` field has the wrong type.
pub const INVENTORY_PARSE_ERROR_YAML: &str = include_str!("../data/inventory_parse_error.yaml");
/// Synthetic example inventory committed with the crate.
pub const EXAMPLE_INVENTORY_YAML: &str = include_str!("../../inventory.example.yaml");
/// Valid inventory fixture with ping, TCP, IPv6 and MAC hint fields.
pub const INVENTORY_REACHABILITY_YAML: &str = include_str!("../data/inventory_reachability.yaml");
/// Inventory fixture with a malformed MAC address.
pub const INVENTORY_INVALID_MAC_YAML: &str = include_str!("../data/inventory_invalid_mac.yaml");
/// Inventory fixture with a nil, unusable MAC address.
pub const INVENTORY_UNUSABLE_MAC_YAML: &str = include_str!("../data/inventory_unusable_mac.yaml");
/// Inventory fixture with a hostname as ping address.
pub const INVENTORY_PING_HOSTNAME_YAML: &str = include_str!("../data/inventory_ping_hostname.yaml");
/// Inventory fixture with an empty ping address.
pub const INVENTORY_PING_EMPTY_ADDRESS_YAML: &str =
    include_str!("../data/inventory_ping_empty_address.yaml");
/// Inventory fixture with a whitespace-prefixed ping address.
pub const INVENTORY_PING_WHITESPACE_ADDRESS_YAML: &str =
    include_str!("../data/inventory_ping_whitespace_address.yaml");
/// Inventory fixture with TCP port zero.
pub const INVENTORY_TCP_ZERO_PORT_YAML: &str = include_str!("../data/inventory_tcp_zero_port.yaml");
/// Inventory fixture with a hostname as TCP address.
pub const INVENTORY_TCP_HOSTNAME_YAML: &str = include_str!("../data/inventory_tcp_hostname.yaml");
/// Inventory fixture with an unknown transport field.
pub const INVENTORY_UNKNOWN_TRANSPORT_FIELD_YAML: &str =
    include_str!("../data/inventory_unknown_transport_field.yaml");
/// Inventory template with a ping device and a loopback TCP device.
pub const INVENTORY_TCP_LOOPBACK_TEMPLATE_YAML: &str =
    include_str!("../data/inventory_tcp_loopback_template.yaml");
/// Placeholder of the loopback TCP port in inventory templates.
pub const INVENTORY_TCP_PORT_PLACEHOLDER: &str = "{{PORT}}";
/// Inventory fixture with a declared MAC hint for an SSH device.
pub const INVENTORY_SSH_MAC_HINT_YAML: &str = include_str!("../data/inventory_ssh_mac_hint.yaml");

/// Device name of the ping inventory fixtures.
pub const TEST_PING_DEVICE_NAME: &str = "ping-a";
/// Device name of the IPv6 ping inventory fixture.
pub const TEST_PING6_DEVICE_NAME: &str = "ping6-a";
/// Device name of the TCP inventory fixtures.
pub const TEST_TCP_DEVICE_NAME: &str = "tcp-a";
/// Device name of the IPv4 TCP inventory fixture.
pub const TEST_TCP4_DEVICE_NAME: &str = "tcp4-a";
/// IPv4 literal used by ping fixtures and tests.
pub const TEST_PING_IPV4_ADDRESS: &str = "192.0.2.20";
/// IPv6 literal used by ping fixtures and tests.
pub const TEST_PING_IPV6_ADDRESS: &str = "2001:db8::21";
/// IPv4 literal used by TCP fixtures and tests.
pub const TEST_TCP_IPV4_ADDRESS: &str = "192.0.2.21";
/// IPv6 literal used by TCP fixtures and tests.
pub const TEST_TCP_IPV6_ADDRESS: &str = "2001:db8::20";
/// TCP port used by TCP fixtures and tests.
pub const TEST_TCP_PORT: u16 = 443;
/// IPv4 TCP port used by TCP fixtures and tests.
pub const TEST_TCP4_PORT: u16 = 80;
/// Normalized synthetic MAC address declared by ping fixtures.
pub const TEST_PING_MAC_ADDRESS: &str = "02:00:00:aa:bb:03";
/// Normalized synthetic MAC address declared by TCP fixtures.
pub const TEST_TCP_MAC_ADDRESS: &str = "02:00:00:aa:bb:04";
/// Malformed synthetic MAC address rejected by inventory parsing.
pub const TEST_INVALID_MAC_ADDRESS: &str = "zz:00:00:aa:bb:03";
/// Unusable nil synthetic MAC address rejected by inventory parsing.
pub const TEST_UNUSABLE_MAC_ADDRESS: &str = "00:00:00:00:00:00";
/// Synthetic MAC hint used by SSH MAC hint tests.
pub const TEST_SSH_HINT_MAC_ADDRESS: &str = "02:00:00:cc:dd:09";
/// Short network-fabric TTL used by reachability fixtures, in seconds.
pub const TEST_NETWORK_FABRIC_TTL_SECONDS: u32 = 900;
/// Single space used to build whitespace-padded probe addresses.
pub const TEST_PROBE_ADDRESS_WHITESPACE: &str = " ";

/// Path of the committed inventory schema, relative to the crate root.
pub const INVENTORY_SCHEMA_FILE_PATH: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/inventory.schema.json");
/// Environment variable that lets the drift test rewrite `inventory.schema.json`.
pub const INVENTORY_SCHEMA_UPDATE_ENVIRONMENT_VARIABLE: &str = "OTTI_UPDATE_INVENTORY_SCHEMA";

/// TTL configured by the valid inventory fixture, in seconds.
pub const TEST_INVENTORY_TTL_SECONDS: u32 = 120;
/// Label key configured by inventory fixtures.
pub const TEST_INVENTORY_LABEL_KEY: &str = "io.otti.role";
/// Label value configured by inventory fixtures.
pub const TEST_INVENTORY_LABEL_VALUE: &str = "synthetic-proxy";
/// Role metadata value configured by inventory metadata fixtures.
pub const TEST_INVENTORY_ROLE_METADATA_VALUE: &str = "synthetic-edge";
/// Whitespace-only metadata key rejected by inventory metadata fixtures.
pub const TEST_INVENTORY_WHITESPACE_METADATA_KEY: &str = "   ";
/// Second ADB device name used by inventory fixtures.
pub const TEST_ADB_DEVICE_NAME: &str = "phone-a";
/// Inventory file name used by flow tests.
pub const TEST_INVENTORY_FILE_NAME: &str = "inventory.yaml";

/// Machine ID fixture with a valid value and trailing newline.
pub const MACHINE_ID_VALID_FIXTURE: &str = include_str!("../data/machine_id_valid.txt");
/// Synthetic valid machine ID without the fixture's trailing newline.
pub const TEST_MACHINE_ID: &str = "0123456789abcdef0123456789abcdef";
/// Machine ID fixture with systemd's uninitialized placeholder.
pub const MACHINE_ID_UNINITIALIZED_FIXTURE: &str =
    include_str!("../data/machine_id_uninitialized.txt");
/// Machine ID fixture containing only a newline.
pub const MACHINE_ID_EMPTY_FIXTURE: &str = include_str!("../data/machine_id_empty.txt");
/// Fixed SSH probe output fixture.
pub const SSH_PROBE_OUTPUT_FIXTURE: &str = include_str!("../data/ssh_probe_output.txt");
/// Fixed SSH probe output fixture with placeholders and one MAC address.
pub const SSH_PROBE_OUTPUT_PLACEHOLDERS_FIXTURE: &str =
    include_str!("../data/ssh_probe_output_placeholders.txt");
/// Fixed SSH probe output fixture reporting an installed otti-agent.
pub const SSH_PROBE_OUTPUT_OTTI_AGENT_FIXTURE: &str =
    include_str!("../data/ssh_probe_output_otti_agent.txt");
/// Synthetic SMBIOS product UUID in the SSH probe fixture.
pub const TEST_PRODUCT_UUID: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
/// Synthetic product serial in the SSH probe fixture.
pub const TEST_PRODUCT_SERIAL: &str = "SYNTHETIC-SERIAL-0001";
/// Synthetic MAC address in SSH probe fixtures.
pub const TEST_MAC_ADDRESS_ONE: &str = "02:00:00:aa:bb:01";
/// Second synthetic MAC address in the SSH probe fixture.
pub const TEST_MAC_ADDRESS_TWO: &str = "02:00:00:aa:bb:02";
/// Synthetic MAC address in the placeholder SSH probe fixture.
pub const TEST_PLACEHOLDER_MAC_ADDRESS: &str = "02:00:00:cc:dd:01";
/// SSH destination used by inventory and probe tests.
pub const TEST_SSH_DESTINATION: &str = "host-a.example.test";
/// ADB mDNS instance used by inventory and probe tests.
pub const TEST_ADB_MDNS_INSTANCE: &str = "adb-synthetic-0001";
/// Explicit ADB target used by inventory and probe tests.
pub const TEST_ADB_EXPLICIT_TARGET: &str = "192.0.2.12:5555";
/// Resolved ADB target of the mDNS fixture instance.
pub const TEST_ADB_RESOLVED_TARGET: &str = "192.0.2.10:5555";
/// Fixed `adb mdns services` listing fixture.
pub const ADB_MDNS_SERVICES_FIXTURE: &str = include_str!("../data/adb_mdns_services.txt");
/// Fixed `adb shell getprop` output fixture.
pub const ADB_GETPROP_FIXTURE: &str = include_str!("../data/adb_getprop.txt");
/// Fixed `adb shell getprop` output fixture with a placeholder serial.
pub const ADB_GETPROP_PLACEHOLDERS_FIXTURE: &str =
    include_str!("../data/adb_getprop_placeholders.txt");
/// Fixed `adb shell getprop` output fixture carrying an `otti_agent` property.
pub const ADB_GETPROP_OTTI_AGENT_FIXTURE: &str = include_str!("../data/adb_getprop_otti_agent.txt");
/// Synthetic Android serial in the getprop fixture.
pub const TEST_ADB_SERIAL: &str = "SYNTHETIC-ADB-0001";
/// Synthetic Android model in the getprop fixture.
pub const TEST_ADB_MODEL: &str = "Synthetic Phone";
/// Synthetic Android device property key in the getprop fixture.
pub const TEST_ADB_DEVICE_PROPERTY_KEY: &str = "ro.product.device";
/// Synthetic Android device property value in the getprop fixture.
pub const TEST_ADB_DEVICE_PROPERTY_VALUE: &str = "synthetic-device";

/// Synthetic collect token returned by the join fixture.
pub const TEST_COLLECT_TOKEN: &str = "otti_66666666666666666666666666666666_6666666666666666666666666666666666666666666666666666666666666666";

/// Identity file name used as a symlink target in weak identity tests.
pub const TEST_IDENTITY_TARGET_FILE_NAME: &str = "identity-target";
/// Join response fixture.
pub const JOIN_RESPONSE_JSON: &str = include_str!("../data/join_response.json");
/// HTTP response fixture for a successful join exchange.
pub const HTTP_JOIN_OK_RESPONSE: &[u8] = include_bytes!("../data/http_join_ok.txt");
/// HTTP response fixture for a successful report upload.
pub const HTTP_REPORT_OK_RESPONSE: &[u8] = include_bytes!("../data/http_report_ok.txt");
/// Synthetic proxy report fixture.
pub const PROXY_REPORT_JSON: &str = include_str!("../data/proxy_report.json");

/// Program flag selecting the inventory file.
pub const CLI_INVENTORY_FLAG: &str = "--inventory";
/// Program flag selecting all inventory devices.
pub const CLI_ALL_FLAG: &str = "--all";
/// Program flag selecting the CLI state directory.
pub const CLI_STATE_DIR_FLAG: &str = "--state-dir";
/// The `enroll` subcommand name.
pub const CLI_ENROLL_COMMAND: &str = "enroll";
/// The `refresh` subcommand name.
pub const CLI_REFRESH_COMMAND: &str = "refresh";
/// Alternate state directory used by parsing tests.
pub const ALTERNATE_STATE_DIR: &str = "/var/lib/otti-cli-test";

/// Synthetic instance identifier used by proxy report tests.
pub const TEST_REPORT_INSTANCE_ID: &str = "6f1c2c1e-0000-4000-8000-000000000001";
/// Synthetic report timestamp used by proxy report tests.
pub const TEST_REPORT_SENT_AT: &str = "1970-01-01T00:15:00Z";

/// Raw MAC address line fixture with duplicates, uppercase and invalid lines.
pub const MAC_LINES_FIXTURE: &str = include_str!("../data/mac_lines.txt");

/// Invalid label key used by inventory fixtures.
pub const TEST_INVALID_LABEL_KEY: &str = "synthetic.label";
/// State directory name used by flow tests under a temporary directory.
pub const TEST_STATE_DIRECTORY_NAME: &str = "state";
/// Synthetic probe failure message used by flow tests.
pub const TEST_PROBE_FAILURE_MESSAGE: &str = "synthetic failure";

/// Inventory fixture with an unsafe device name.
pub const INVENTORY_INVALID_DEVICE_NAME_YAML: &str =
    include_str!("../data/inventory_invalid_device_name.yaml");
/// Unsafe device name in the invalid-name fixture.
pub const TEST_INVALID_DEVICE_NAME: &str = "a/b";
/// Fixed `adb mdns services` fixture with a pairing service for the first
/// instance.
pub const ADB_MDNS_SERVICES_PAIRING_FIXTURE: &str =
    include_str!("../data/adb_mdns_services_pairing.txt");
/// Resolved ADB target of the second mDNS fixture instance.
pub const TEST_ADB_SECOND_RESOLVED_TARGET: &str = "192.0.2.11:5555";
/// Second ADB mDNS instance in the fixtures.
pub const TEST_ADB_SECOND_MDNS_INSTANCE: &str = "adb-synthetic-0002";
/// Permission mode of an existing state directory used by regression tests.
pub const EXISTING_STATE_DIRECTORY_MODE: u32 = 0o755;

/// Fixed `adb mdns services` fixture with a trailing-dot connect service type.
pub const ADB_MDNS_SERVICES_TRAILING_DOT_FIXTURE: &str =
    include_str!("../data/adb_mdns_services_trailing_dot.txt");

/// Exact SSH probe script line skipping the loopback interface.
pub const SSH_PROBE_LOOPBACK_CHECK_LINE: &str = r#"  [ "$interface_name" = "lo" ] && continue"#;
/// Exact SSH probe script line skipping interfaces without a device entry.
pub const SSH_PROBE_DEVICE_CHECK_LINE: &str =
    r#"  [ -e "${address_file%/address}/device" ] || continue"#;
/// Markers that identify an installed otti-agent on a probed device.
pub const SSH_PROBE_OTTI_AGENT_MARKERS: [&str; 10] = [
    "command -v otti-agent",
    "/usr/local/bin/otti-agent",
    "/usr/bin/otti-agent",
    "/etc/otti/agent.yaml",
    "/usr/local/etc/otti/agent.yaml",
    "/etc/systemd/system/otti-agent.service",
    "/usr/lib/systemd/system/otti-agent.service",
    "/Library/LaunchDaemons/io.openbackbone.otti-agent.plist",
    "/var/lib/otti-agent",
    "/root/.local/state/otti-agent",
];
/// Existing state directory name used by permission regression tests.
pub const TEST_EXISTING_STATE_DIRECTORY_NAME: &str = "existing-state";
/// Permission mode of a permissive token file used by security tests.
pub const PERMISSIVE_FILE_MODE: u32 = 0o644;

/// Group of the synthetic candidate node.
pub const TEST_CHECK_GROUP: &str = "app";
/// Candidate dependency label key.
pub const TEST_LABEL_DEPENDS_ON_KEY: &str = "io.otti.depends_on";
/// Candidate dependency label value in the flat label fixtures.
pub const TEST_LABEL_DEPENDS_ON_VALUE: &str = "db";
/// Candidate route host label key.
pub const TEST_LABEL_ROUTE_HOST_KEY: &str = "io.otti.route.web.host";
/// Candidate route host label value in the flat label fixtures.
pub const TEST_LABEL_ROUTE_HOST_VALUE: &str = "web.example.test";
/// Candidate route host label key added by a `--label` argument.
pub const TEST_LABEL_ROUTE_API_HOST_KEY: &str = "io.otti.route.api.host";
/// Candidate route host label value added by a `--label` argument.
pub const TEST_LABEL_ROUTE_API_HOST_VALUE: &str = "api.example.test";
/// Dependency label value that overrides the flat label fixture.
pub const TEST_LABEL_OVERRIDE_VALUE: &str = "cache";
/// Label file name used by candidate label loading tests.
pub const CHECK_LABELS_FILE_NAME: &str = "labels.yaml";
/// Label file name used by non-map candidate label loading tests.
pub const CHECK_LABELS_NOT_A_MAP_FILE_NAME: &str = "not-a-map.yaml";
/// Label file name used by malformed candidate label loading tests.
pub const CHECK_LABELS_MALFORMED_FILE_NAME: &str = "malformed-labels.yaml";
/// Label file name used by missing candidate label loading tests.
pub const CHECK_LABELS_MISSING_FILE_NAME: &str = "missing-labels.yaml";
/// Rule ID of the error violation fixture.
pub const TEST_RULE_REF_DANGLING: &str = "ref.dangling";
/// Label value of the error violation fixture.
pub const TEST_LABEL_DANGLING_VALUE: &str = "missing";
/// Rule ID of the warning violation fixture.
pub const TEST_RULE_LABEL_UNKNOWN_KEY: &str = "label.unknown_key";
/// Label key of the warning violation fixture.
pub const TEST_LABEL_UNKNOWN_KEY: &str = "io.otti.mystery";
/// Label value of the warning violation fixture.
pub const TEST_LABEL_UNKNOWN_VALUE: &str = "unknown";

/// Change fixture in the open state with overrides.
pub const CHANGE_OPEN_JSON: &str = include_str!("../data/change_open.json");
/// Change open response fixture with grouped blast radius.
pub const CHANGE_OPEN_RESPONSE_JSON: &str = include_str!("../data/change_open_response.json");
/// Change fixture after a lease renewal.
pub const CHANGE_RENEWED_JSON: &str = include_str!("../data/change_renewed.json");
/// Change fixture in the closed state.
pub const CHANGE_CLOSED_JSON: &str = include_str!("../data/change_closed.json");
/// Change fixture in the abandoned state.
pub const CHANGE_ABANDONED_JSON: &str = include_str!("../data/change_abandoned.json");
/// List response fixture with an open and a closed change.
pub const CHANGES_LIST_JSON: &str = include_str!("../data/changes_list.json");
/// Raw HTTP response fixture for an opened change.
pub const HTTP_CHANGE_OPEN_CREATED_RESPONSE: &[u8] =
    include_bytes!("../data/http_change_open_created.txt");
/// Raw HTTP response fixture for a change list.
pub const HTTP_CHANGES_LIST_OK_RESPONSE: &[u8] = include_bytes!("../data/http_changes_list_ok.txt");
/// Raw HTTP response fixture for showing one change.
pub const HTTP_CHANGE_SHOW_OK_RESPONSE: &[u8] = include_bytes!("../data/http_change_show_ok.txt");
/// Raw HTTP response fixture for a renewed change.
pub const HTTP_CHANGE_RENEW_OK_RESPONSE: &[u8] = include_bytes!("../data/http_change_renew_ok.txt");
/// Raw HTTP response fixture for a closed change.
pub const HTTP_CHANGE_CLOSED_OK_RESPONSE: &[u8] =
    include_bytes!("../data/http_change_closed_ok.txt");
/// Raw HTTP response fixture for an abandoned change.
pub const HTTP_CHANGE_ABANDONED_OK_RESPONSE: &[u8] =
    include_bytes!("../data/http_change_abandoned_ok.txt");
/// Change conflict RFC 9457 problem fixture.
pub const PROBLEM_CHANGE_CONFLICT_JSON: &str = include_str!("../data/problem_change_conflict.json");
/// Ambiguous change touch RFC 9457 problem fixture.
pub const PROBLEM_CHANGE_TOUCH_AMBIGUOUS_JSON: &str =
    include_str!("../data/problem_change_touch_ambiguous.json");
/// Change not found RFC 9457 problem fixture.
pub const PROBLEM_CHANGE_NOT_FOUND_JSON: &str =
    include_str!("../data/problem_change_not_found.json");
/// Change touch not found RFC 9457 problem fixture.
pub const PROBLEM_CHANGE_TOUCH_NOT_FOUND_JSON: &str =
    include_str!("../data/problem_change_touch_not_found.json");
/// Change not open RFC 9457 problem fixture.
pub const PROBLEM_CHANGE_NOT_OPEN_JSON: &str = include_str!("../data/problem_change_not_open.json");
/// Invalid change lease RFC 9457 problem fixture.
pub const PROBLEM_CHANGE_INVALID_LEASE_JSON: &str =
    include_str!("../data/problem_change_invalid_lease.json");
/// Forbidden change request RFC 9457 problem fixture.
pub const PROBLEM_CHANGE_FORBIDDEN_JSON: &str =
    include_str!("../data/problem_change_forbidden.json");
/// Raw HTTP response fixture for a change conflict.
pub const HTTP_CHANGE_CONFLICT_RESPONSE: &[u8] = include_bytes!("../data/http_change_conflict.txt");
/// Raw HTTP response fixture for an ambiguous change touch.
pub const HTTP_CHANGE_TOUCH_AMBIGUOUS_RESPONSE: &[u8] =
    include_bytes!("../data/http_change_touch_ambiguous.txt");
/// Raw HTTP response fixture for a missing change.
pub const HTTP_CHANGE_NOT_FOUND_RESPONSE: &[u8] =
    include_bytes!("../data/http_change_not_found.txt");
/// Raw HTTP response fixture for a missing change touch.
pub const HTTP_CHANGE_TOUCH_NOT_FOUND_RESPONSE: &[u8] =
    include_bytes!("../data/http_change_touch_not_found.txt");
/// Raw HTTP response fixture for a change that is not open.
pub const HTTP_CHANGE_NOT_OPEN_RESPONSE: &[u8] = include_bytes!("../data/http_change_not_open.txt");
/// Raw HTTP response fixture for an invalid change lease.
pub const HTTP_CHANGE_INVALID_LEASE_RESPONSE: &[u8] =
    include_bytes!("../data/http_change_invalid_lease.txt");
/// Raw HTTP response fixture for a forbidden change request.
pub const HTTP_CHANGE_FORBIDDEN_RESPONSE: &[u8] =
    include_bytes!("../data/http_change_forbidden.txt");

/// ID of the open change fixture.
pub const TEST_CHANGE_ID: &str = "chg-0001";
/// Intent of the open change fixture.
pub const TEST_CHANGE_INTENT: &str = "deploy database update";
/// Actor of the open change fixture.
pub const TEST_CHANGE_ACTOR: &str = "agent-a";
/// Touch text of the open change fixture.
pub const TEST_CHANGE_TOUCH_TEXT: &str = "host-a/app/db";
/// Resolved node ID of the open change fixture touch.
pub const TEST_CHANGE_TOUCH_NODE_ID: &str = "node-2";
/// Owner token ID of the open change fixture.
pub const TEST_CHANGE_OWNER_TOKEN_ID: &str = "0123456789abcdef0123456789abcdef";
/// Opened-at timestamp of the change fixtures.
pub const TEST_CHANGE_OPENED_AT: &str = "2026-01-01T00:00:00Z";
/// Expires-at timestamp of the open change fixture.
pub const TEST_CHANGE_EXPIRES_AT: &str = "2026-01-01T00:05:00Z";
/// Expires-at timestamp of the renewed change fixture.
pub const TEST_CHANGE_RENEWED_EXPIRES_AT: &str = "2026-01-01T00:10:00Z";
/// Lease length of the open change fixture, in seconds.
pub const TEST_CHANGE_LEASE_SECONDS: u32 = 300;
/// Lease length of the renewed change fixture, in seconds.
pub const TEST_CHANGE_RENEWED_LEASE_SECONDS: u32 = 600;
/// Overridden change ID in the open change fixture.
pub const TEST_CHANGE_OVERRIDDEN_ID: &str = "chg-0000";
/// Override reason in the open change fixture.
pub const TEST_CHANGE_OVERRIDE_REASON: &str = "approved maintenance window";
/// Internal node ID of the open change blast-radius entry.
pub const TEST_CHANGE_BLAST_RADIUS_ENTRY_NODE_ID: &str = "node-5";
/// Public ID of the open change blast-radius entry.
pub const TEST_CHANGE_BLAST_RADIUS_ENTRY_PUBLIC_ID: &str = "host-a/app/web";
/// ID of the closed change fixture.
pub const TEST_CHANGE_CLOSED_ID: &str = "chg-0002";
/// Intent of the closed change fixture.
pub const TEST_CHANGE_CLOSED_INTENT: &str = "restart web";
/// Actor of the closed change fixture.
pub const TEST_CHANGE_CLOSED_ACTOR: &str = "agent-b";
/// Touch text of the closed change fixture.
pub const TEST_CHANGE_CLOSED_TOUCH_TEXT: &str = "web";
/// Resolved node ID of the closed change fixture touch.
pub const TEST_CHANGE_CLOSED_TOUCH_NODE_ID: &str = "node-3";
/// Opened-at timestamp of the closed change fixture.
pub const TEST_CHANGE_CLOSED_OPENED_AT: &str = "2026-01-01T01:00:00Z";
/// Expires-at timestamp of the closed change fixture.
pub const TEST_CHANGE_CLOSED_EXPIRES_AT: &str = "2026-01-01T01:05:00Z";
/// Closed-at timestamp of the closed change fixture.
pub const TEST_CHANGE_CLOSED_AT: &str = "2026-01-01T01:02:00Z";
/// Change ID that does not exist in problem fixtures.
pub const MISSING_CHANGE_ID: &str = "chg-missing";
/// Synthetic timestamp formatting error text used by exit code tests.
pub const TEST_TIMESTAMP_FORMAT_ERROR: &str = "synthetic timestamp format error";
/// JSON key of a change lease length in seconds.
pub const CHANGE_LEASE_SECONDS_KEY: &str = "lease_seconds";
/// Empty JSON object sent when an endpoint takes no request body.
pub const EMPTY_REQUEST_BODY: &str = "{}";
/// Empty string rejected where non-empty text is required.
pub const EMPTY_TEXT: &str = "";
/// Change IDs that name no single path segment and must be rejected.
pub const INVALID_CHANGE_IDS: [&str; 3] =
    [EMPTY_TEXT, PATH_CURRENT_DIRECTORY, PATH_PARENT_DIRECTORY];
/// Change ID containing a slash.
pub const CHANGE_ID_WITH_SLASH: &str = "chg/one";
/// Slash-containing change ID percent-encoded as one path segment.
pub const ENCODED_CHANGE_ID_WITH_SLASH: &str = "chg%2Fone";
/// Change ID attempting to reach another endpoint through dot segments.
pub const CHANGE_ID_WITH_TRAVERSAL: &str = "../graph";
/// Traversal change ID percent-encoded as one path segment.
pub const ENCODED_CHANGE_ID_WITH_TRAVERSAL: &str = "..%2Fgraph";
/// Change ID trying to escape a nested change endpoint path.
pub const CHANGE_ID_WITH_NESTED_TRAVERSAL: &str = "abc/../../join-tokens";
/// Nested traversal change ID percent-encoded as one path segment.
pub const ENCODED_CHANGE_ID_WITH_NESTED_TRAVERSAL: &str = "abc%2F..%2F..%2Fjoin-tokens";
/// Change ID containing query and fragment delimiters.
pub const CHANGE_ID_WITH_QUERY_AND_FRAGMENT: &str = "chg?x#y";
/// Query-and-fragment change ID percent-encoded as one path segment.
pub const ENCODED_CHANGE_ID_WITH_QUERY_AND_FRAGMENT: &str = "chg%3Fx%23y";
/// Raw and expected percent-encoded change ID path segments.
pub const ENCODED_CHANGE_ID_CASES: [(&str, &str); 4] = [
    (CHANGE_ID_WITH_SLASH, ENCODED_CHANGE_ID_WITH_SLASH),
    (CHANGE_ID_WITH_TRAVERSAL, ENCODED_CHANGE_ID_WITH_TRAVERSAL),
    (
        CHANGE_ID_WITH_NESTED_TRAVERSAL,
        ENCODED_CHANGE_ID_WITH_NESTED_TRAVERSAL,
    ),
    (
        CHANGE_ID_WITH_QUERY_AND_FRAGMENT,
        ENCODED_CHANGE_ID_WITH_QUERY_AND_FRAGMENT,
    ),
];

/// Program flag selecting the change intent.
pub const CLI_INTENT_FLAG: &str = "--intent";
/// Program flag selecting the change actor.
pub const CLI_ACTOR_FLAG: &str = "--actor";
/// Program flag selecting one change touch.
pub const CLI_TOUCH_FLAG: &str = "--touch";
/// Program flag selecting the change lease length.
pub const CLI_LEASE_SECONDS_FLAG: &str = "--lease-seconds";
/// Program flag selecting the change override reason.
pub const CLI_OVERRIDE_REASON_FLAG: &str = "--override-reason";
/// The `change` subcommand name.
pub const CLI_CHANGE_COMMAND: &str = "change";
/// The `change open` subcommand name.
pub const CLI_CHANGE_OPEN_COMMAND: &str = "open";
/// The `change list` subcommand name.
pub const CLI_CHANGE_LIST_COMMAND: &str = "list";
/// The `change show` subcommand name.
pub const CLI_CHANGE_SHOW_COMMAND: &str = "show";
/// The `change renew` subcommand name.
pub const CLI_CHANGE_RENEW_COMMAND: &str = "renew";
/// The `change close` subcommand name.
pub const CLI_CHANGE_CLOSE_COMMAND: &str = "close";
/// The `change abandon` subcommand name.
pub const CLI_CHANGE_ABANDON_COMMAND: &str = "abandon";

/// Suffix of an HTTP/1.1 request line after the request target.
pub const HTTP_REQUEST_LINE_VERSION_SUFFIX: &str = " HTTP/1.1";
/// Terminator of an HTTP/1.1 request line.
pub const HTTP_REQUEST_LINE_TERMINATOR: &str = "\r\n";

/// Timeout used by bounded command runner timeout tests, in milliseconds.
pub const COMMAND_TEST_TIMEOUT_MILLISECONDS: u64 = 200;
/// Timeout used by successful bounded command runner tests, in milliseconds.
pub const COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS: u64 = 10_000;
/// Shell program used by bounded command runner tests.
pub const COMMAND_TEST_SHELL_PROGRAM: &str = "/bin/sh";
/// Flag that passes a command string to the test shell.
pub const COMMAND_TEST_SHELL_COMMAND_FLAG: &str = "-c";
/// Shell script printing success output in bounded command runner tests.
pub const COMMAND_TEST_SUCCESS_SCRIPT: &str = "printf 'bounded-command-success'";
/// Output expected from the bounded command runner success script.
pub const COMMAND_TEST_SUCCESS_OUTPUT: &str = "bounded-command-success";
/// Shell script hanging longer than the bounded command runner timeout.
pub const COMMAND_TEST_HUNG_SCRIPT: &str = "sleep 5";
/// Shell script whose background descendant keeps the output pipe open.
pub const COMMAND_TEST_DESCENDANT_SCRIPT: &str = "sleep 5 &";
/// Shell script writing stderr and exiting unsuccessfully.
pub const COMMAND_TEST_FAILURE_SCRIPT: &str = "printf 'bounded-command-failure' >&2; exit 1";
/// Stderr expected from the bounded command runner failure script.
pub const COMMAND_TEST_FAILURE_STDERR: &str = "bounded-command-failure";
/// Shell script exiting unsuccessfully without stderr.
pub const COMMAND_TEST_EMPTY_FAILURE_SCRIPT: &str = "exit 1";
/// Synthetic missing program used to test command spawn failures.
pub const COMMAND_TEST_MISSING_PROGRAM: &str = "otti-synthetic-missing-command";
/// Synthetic I/O error message used to test command error display.
pub const COMMAND_TEST_IO_ERROR_MESSAGE: &str = "synthetic command I/O error";

/// macOS `netstat -rn` discovery fixture.
pub const DISCOVER_MACOS_NETSTAT_RN_FIXTURE: &str =
    include_str!("../data/discover/macos_netstat_rn.txt");
/// macOS `scutil --dns` discovery fixture.
pub const DISCOVER_MACOS_SCUTIL_DNS_FIXTURE: &str =
    include_str!("../data/discover/macos_scutil_dns.txt");
/// macOS `arp -an` discovery fixture.
pub const DISCOVER_MACOS_ARP_AN_FIXTURE: &str = include_str!("../data/discover/macos_arp_an.txt");
/// macOS `ndp -an` discovery fixture.
pub const DISCOVER_MACOS_NDP_AN_FIXTURE: &str = include_str!("../data/discover/macos_ndp_an.txt");
/// Linux `ip route show default` discovery fixture.
pub const DISCOVER_LINUX_IP_ROUTE_DEFAULT_FIXTURE: &str =
    include_str!("../data/discover/linux_ip_route_default.txt");
/// Linux `ip -6 route show default` discovery fixture.
pub const DISCOVER_LINUX_IP_ROUTE6_DEFAULT_FIXTURE: &str =
    include_str!("../data/discover/linux_ip_route6_default.txt");
/// Linux `route -n` discovery fixture.
pub const DISCOVER_LINUX_ROUTE_N_FIXTURE: &str = include_str!("../data/discover/linux_route_n.txt");
/// Linux gateway parser fixture combining iproute2 and net-tools formats.
pub const DISCOVER_LINUX_GATEWAYS_PARSER_FIXTURE: &str =
    include_str!("../data/discover/linux_gateways_parser.txt");
/// Linux `resolvectl status` discovery fixture.
pub const DISCOVER_LINUX_RESOLVECTL_STATUS_FIXTURE: &str =
    include_str!("../data/discover/linux_resolvectl_status.txt");
/// Linux `/etc/resolv.conf` discovery fixture.
pub const DISCOVER_LINUX_RESOLV_CONF_FIXTURE: &str =
    include_str!("../data/discover/linux_resolv_conf.txt");
/// Linux `ip neigh` discovery fixture combining IPv4 and IPv6 rows.
pub const DISCOVER_LINUX_IP_NEIGH_FIXTURE: &str =
    include_str!("../data/discover/linux_ip_neigh.txt");
/// Linux `arp -an` discovery fixture.
pub const DISCOVER_LINUX_ARP_AN_FIXTURE: &str = include_str!("../data/discover/linux_arp_an.txt");
/// Expected human-readable full macOS discovery report fixture.
pub const DISCOVER_REPORT_HUMAN_FIXTURE: &str =
    include_str!("../data/discover/discover_report_human.txt");
/// Expected human-readable empty Linux discovery report fixture.
pub const DISCOVER_REPORT_EMPTY_HUMAN_FIXTURE: &str =
    include_str!("../data/discover/discover_report_empty_human.txt");
/// Expected JSON full macOS discovery report fixture.
pub const DISCOVER_REPORT_JSON_FIXTURE: &str =
    include_str!("../data/discover/discover_report.json");
/// Synthetic multiline failure detail used to test warning sanitization.
pub const DISCOVER_TEST_FAILURE_DETAIL: &str = "synthetic discovery failure\n  second detail";
/// Sanitized form of the synthetic multiline failure detail.
pub const DISCOVER_TEST_SANITIZED_FAILURE_DETAIL: &str =
    "synthetic discovery failure second detail";
/// Synthetic fallback failure detail used by discovery warning tests.
pub const DISCOVER_TEST_FALLBACK_FAILURE_DETAIL: &str = "synthetic fallback failure";
/// Failed discovery source labels expected in warning order.
pub const DISCOVER_TEST_FAILED_SOURCE_LABELS: [&str; 5] = [
    DISCOVER_SOURCE_IPV4_DEFAULT_GATEWAYS,
    DISCOVER_SOURCE_IPV6_DEFAULT_GATEWAYS,
    DISCOVER_SOURCE_DNS_RESOLVERS,
    DISCOVER_SOURCE_IPV4_NEIGHBOURS,
    DISCOVER_SOURCE_IPV6_NEIGHBOURS,
];
/// Unexpected legacy warning text that discovery warnings must not contain.
pub const DISCOVER_TEST_UNEXPECTED_WARNING_TEXT: &str = "probe command";
/// Subnet broadcast address of discovery neighbour fixtures.
pub const DISCOVER_TEST_SUBNET_BROADCAST_ADDRESS: &str = "192.0.2.255";

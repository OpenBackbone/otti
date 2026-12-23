//! Constants of the crate.

use otti_api::Liveness;
use otti_api::constant::NODE_IDENTITY_HEX_LENGTH;

pub use otti_api::constant::PROXY_TRANSPORT_METADATA_KEY;

/// Program name of the CLI binary.
pub const CLI_PROGRAM_NAME: &str = "otti";
/// Environment variable holding the default server URL.
pub const ENV_SERVER_URL: &str = "OTTI_SERVER";
/// Environment variable holding the default token file path.
pub const ENV_TOKEN_FILE: &str = "OTTI_TOKEN_FILE";
/// Environment variable holding the CLI configuration file path.
pub const ENV_CONFIG_FILE: &str = "OTTI_CONFIG";
/// File name of the CLI configuration file in the config directory.
pub const CONFIG_FILE_NAME: &str = "config.yaml";
/// Format version of the CLI configuration file.
pub const CLI_CONFIG_FORMAT: u32 = 1;
/// Error message when no Otti server is configured.
pub const MISSING_SERVER_CONFIG_MESSAGE: &str = "no Otti server configured; run `otti connect`";
/// Error message when no bearer token file is configured.
pub const MISSING_TOKEN_FILE_CONFIG_MESSAGE: &str =
    "no bearer token file configured; run `otti connect`";
/// Default base URL of the Otti server.
pub const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:8787";

/// Scheme of plain HTTP server URLs.
pub const HTTP_SCHEME: &str = "http";
/// Scheme of HTTPS server URLs.
pub const HTTPS_SCHEME: &str = "https";
/// Path segment separator used when joining endpoint paths to a base URL.
pub const URL_PATH_SEPARATOR: char = '/';

/// Header name carrying the bearer token on API requests.
pub const AUTHORIZATION_HEADER_NAME: &str = "Authorization";
/// User agent sent with API requests.
pub const CLI_USER_AGENT: &str = concat!("otti/", env!("CARGO_PKG_VERSION"));
/// Connect timeout of API requests, in seconds.
pub const API_CONNECT_TIMEOUT_SECONDS: u64 = 5;
/// Global timeout of a complete API request, in seconds.
pub const API_GLOBAL_TIMEOUT_SECONDS: u64 = 10;
/// Per-read timeout of API response bodies, in seconds.
pub const API_READ_TIMEOUT_SECONDS: u64 = 8;
/// Maximum redirects a CLI API request follows, so bearer tokens never leave
/// the configured origin.
pub const API_MAX_REDIRECTS: u32 = 0;

/// First HTTP status code treated as success.
pub const HTTP_STATUS_SUCCESS_MIN: u16 = 200;
/// First HTTP status code after the success range.
pub const HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE: u16 = 300;
/// HTTP status code of an unauthorized response.
pub const HTTP_STATUS_UNAUTHORIZED: u16 = 401;
/// HTTP status code of a forbidden response.
pub const HTTP_STATUS_FORBIDDEN: u16 = 403;
/// HTTP status code of a not found response.
pub const HTTP_STATUS_NOT_FOUND: u16 = 404;
/// HTTP status code of a conflict response.
pub const HTTP_STATUS_CONFLICT: u16 = 409;
/// First HTTP status code in the client error range.
pub const HTTP_STATUS_CLIENT_ERROR_MIN: u16 = 400;
/// First HTTP status code after the client error range.
pub const HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE: u16 = 500;

/// Prefix of an API error message carrying the HTTP status.
pub const HTTP_ERROR_MESSAGE_PREFIX: &str = "HTTP ";
/// Separator between an HTTP status and a problem code in an error message.
pub const HTTP_ERROR_STATUS_SEPARATOR: &str = " ";
/// Separator between a problem code and its detail in an error message.
pub const PROBLEM_CODE_DETAIL_SEPARATOR: &str = ": ";
/// Prefix of the candidate list appended to an ambiguous problem message.
pub const PROBLEM_CANDIDATES_PREFIX: &str = " (candidates: ";
/// Separator between candidates in an error message.
pub const PROBLEM_CANDIDATE_SEPARATOR: &str = ", ";
/// Suffix of the candidate list appended to an ambiguous problem message.
pub const PROBLEM_CANDIDATES_SUFFIX: &str = ")";

/// Fallback problem title when an error body is not a valid RFC 9457 problem.
pub const FALLBACK_PROBLEM_TITLE: &str = "HTTP error";
/// Fallback problem code when an error body is not a valid RFC 9457 problem.
pub const FALLBACK_PROBLEM_CODE: &str = "http_error";
/// Maximum length of fallback problem detail taken from a non-problem body.
pub const FALLBACK_PROBLEM_DETAIL_MAX_LENGTH: usize = 200;

/// Prefix of a message when an API request could not be sent.
pub const API_REQUEST_FAILED_PREFIX: &str = "request to ";
/// Separator between the API request URL and its failure cause.
pub const API_REQUEST_FAILED_SEPARATOR: &str = " failed: ";
/// Prefix of a message when reading an API response body failed.
pub const API_RESPONSE_READ_FAILED_PREFIX: &str = "failed to read response body: ";
/// Prefix of a message when an API response body is not valid JSON.
pub const API_INVALID_RESPONSE_JSON_PREFIX: &str = "invalid JSON response: ";

/// Line terminator of formatted command output.
pub const LINE_TERMINATOR: &str = "\n";
/// Separator between fields on a human-readable output line.
pub const OUTPUT_FIELD_SEPARATOR: &str = " ";
/// Separator before an impact path step.
pub const OUTPUT_PATH_SEPARATOR: &str = " -> ";
/// Separator between an impact step's edge kind and node.
pub const OUTPUT_STEP_SEPARATOR: &str = ":";

/// Human-readable label of a `hosts` edge.
pub const OUTPUT_EDGE_HOSTS: &str = "hosts";
/// Human-readable label of a `depends_on` edge.
pub const OUTPUT_EDGE_DEPENDS_ON: &str = "depends_on";
/// Human-readable label of a `startup` edge.
pub const OUTPUT_EDGE_STARTUP: &str = "startup";
/// Human-readable label of a `route_destination` edge.
pub const OUTPUT_EDGE_ROUTE_DESTINATION: &str = "route_destination";
/// Human-readable label of a `route_via` edge.
pub const OUTPUT_EDGE_ROUTE_VIA: &str = "route_via";

/// Exit code of a successful command.
pub const EXIT_CODE_SUCCESS: u8 = 0;
/// Exit code of a domain outcome that is not a success.
pub const EXIT_CODE_DOMAIN: u8 = 1;
/// Exit code of a usage, configuration, connection, auth or server failure.
pub const EXIT_CODE_FAILURE: u8 = 2;
/// Exit code of a change conflict outcome.
pub const EXIT_CODE_CONFLICT: u8 = 3;

/// Environment variable holding the default CLI state directory.
pub const ENV_STATE_DIR: &str = "OTTI_STATE_DIR";

/// Format version of the inventory YAML file.
pub const INVENTORY_FORMAT: u32 = 1;
/// Default liveness TTL of a proxy device report, in seconds.
pub const DEFAULT_INVENTORY_TTL_SECONDS: u32 = 86400;

/// Directory name holding proxy tokens and weak identities inside the state
/// directory.
pub const PROXY_DIRECTORY_NAME: &str = "proxy";
/// Suffix of a proxy device's collect token file.
pub const PROXY_TOKEN_FILE_SUFFIX: &str = ".token";
/// Suffix of a proxy device's persisted weak identity file.
pub const PROXY_IDENTITY_FILE_SUFFIX: &str = ".identity";
/// Suffix of a temporary file used while atomically replacing a state file.
pub const STATE_FILE_TEMP_SUFFIX: &str = ".tmp";
/// Permission mode of a private state file.
pub const PRIVATE_FILE_MODE: u32 = 0o600;
/// Permission mode of a private state directory.
pub const PRIVATE_DIRECTORY_MODE: u32 = 0o700;
/// Mask selecting permission bits from a file mode.
pub const PERMISSION_BITS_MASK: u32 = 0o777;
/// Random bytes in a persisted weak proxy identity.
pub const WEAK_IDENTITY_BYTES: usize = NODE_IDENTITY_HEX_LENGTH / 2;

/// Metadata value of the SSH transport.
pub const TRANSPORT_NAME_SSH: &str = "ssh";
/// Metadata value of the ADB transport.
pub const TRANSPORT_NAME_ADB: &str = "adb";
/// Metadata value of the ping transport.
pub const TRANSPORT_NAME_PING: &str = "ping";
/// Metadata value of the TCP transport.
pub const TRANSPORT_NAME_TCP: &str = "tcp";
/// Sequence number carried by every proxy report.
pub const PROXY_REPORT_SEQUENCE: u64 = 1;

/// Program of the fixed SSH probe.
pub const SSH_COMMAND: &str = "ssh";
/// Option flag passed to the SSH probe command.
pub const SSH_OPTION_FLAG: &str = "-o";
/// SSH option disabling interactive authentication prompts.
pub const SSH_BATCH_MODE_OPTION: &str = "BatchMode=yes";
/// SSH option requiring a known host key.
pub const SSH_STRICT_HOST_KEY_CHECKING_OPTION: &str = "StrictHostKeyChecking=yes";
/// SSH option bounding the connection attempt.
pub const SSH_CONNECT_TIMEOUT_OPTION: &str = "ConnectTimeout=10";
/// Fixed remote probe script passed to the SSH command.
pub const SSH_PROBE_SCRIPT: &str = include_str!("../probes/ssh_probe.sh");
/// Prefix of a machine-id field in SSH probe output.
pub const SSH_OUTPUT_MACHINE_ID_KEY: &str = "machine_id";
/// Prefix of a product UUID field in SSH probe output.
pub const SSH_OUTPUT_PRODUCT_UUID_KEY: &str = "product_uuid";
/// Prefix of a product serial field in SSH probe output.
pub const SSH_OUTPUT_PRODUCT_SERIAL_KEY: &str = "product_serial";
/// Prefix of a MAC address field in SSH probe output.
pub const SSH_OUTPUT_MAC_KEY: &str = "mac";
/// Key of the `otti-agent` presence field in SSH probe output.
pub const SSH_OUTPUT_OTTI_AGENT_KEY: &str = "otti_agent";
/// Value of the `otti-agent` presence field when the agent is installed.
pub const SSH_OUTPUT_OTTI_AGENT_PRESENT_VALUE: &str = "present";
/// Separator between a probe output field name and its value.
pub const PROBE_OUTPUT_FIELD_SEPARATOR: char = '=';

/// Program of the fixed ADB probe.
pub const ADB_COMMAND: &str = "adb";
/// Arguments listing Android ADB mDNS services.
pub const ADB_MDNS_SERVICES_ARGUMENTS: [&str; 2] = ["mdns", "services"];
/// Separator between fields of one `adb mdns services` line.
pub const ADB_MDNS_SERVICES_FIELD_SEPARATOR: char = '\t';
/// Number of fields in one `adb mdns services` line.
pub const ADB_MDNS_SERVICES_FIELD_COUNT: usize = 3;
/// Trailing dot Bonjour may append to an ADB mDNS service type.
pub const ADB_MDNS_SERVICE_TRAILING_DOT: char = '.';
/// Prefix of an ADB mDNS target.
pub const ADB_MDNS_TARGET_PREFIX: &str = "mdns:";
/// Flag selecting one ADB device target.
pub const ADB_SELECT_DEVICE_FLAG: &str = "-s";
/// ADB shell subcommand of fixed device reads.
pub const ADB_SHELL_COMMAND: &str = "shell";
/// ADB command printing device system properties.
pub const ADB_GETPROP_COMMAND: &str = "getprop";
/// Android system property holding the device serial number.
pub const ADB_PROPERTY_SERIAL: &str = "ro.serialno";
/// Android system property holding the device model.
pub const ADB_PROPERTY_MODEL: &str = "ro.product.model";
/// Separator between the host and port of an ADB target.
pub const ADB_HOST_PORT_SEPARATOR: char = ':';
/// Minimum valid TCP port of an ADB target.
pub const ADB_PORT_MIN: u16 = 1;
/// Maximum valid TCP port of an ADB target.
pub const ADB_PORT_MAX: u16 = 65535;
/// Opening bracket of an ADB `getprop` property key or value.
pub const ADB_PROPERTY_BRACKET_OPEN: char = '[';
/// Closing bracket of an ADB `getprop` property key or value.
pub const ADB_PROPERTY_BRACKET_CLOSE: char = ']';
/// Separator between an ADB `getprop` property key and its value.
pub const ADB_PROPERTY_KEY_VALUE_SEPARATOR: char = ':';
/// Serial placeholder values that never identify a device.
pub const SERIAL_PLACEHOLDER_VALUES: [&str; 16] = [
    "unknown",
    "none",
    "not specified",
    "To Be Filled By O.E.M.",
    "To Be Filled By O.E.M",
    "System Serial Number",
    "Default string",
    "0",
    "0123456789",
    "Not Applicable",
    "Not Available",
    "N/A",
    "NA",
    "Serial Number",
    "Chassis Serial Number",
    "Asset Tag",
];

/// Liveness of a node that runs as a single instance.
pub const SINGLE_NODE_LIVENESS: Liveness = Liveness {
    running: true,
    replicas: 1,
    running_replicas: 1,
};

/// Error message when a state path exists but is not a directory.
pub const STATE_PATH_NOT_DIRECTORY_MESSAGE: &str = "state path is not a directory";
/// Error message when an atomic state file path has no file name.
pub const STATE_FILE_NAME_MISSING_MESSAGE: &str = "state file path has no file name";
/// Error message when a state file is not a private regular file.
pub const PRIVATE_FILE_INVALID_MESSAGE: &str = "state file is not a private regular file";

/// First lowercase hex letter byte.
pub const LOWERCASE_HEX_FIRST_BYTE: u8 = b'a';
/// Last lowercase hex letter byte.
pub const LOWERCASE_HEX_LAST_BYTE: u8 = b'f';

/// SSH destination or ADB target prefix that starts an unsafe option
/// argument.
pub const TARGET_OPTION_PREFIX: &str = "-";
/// Failure message used when a command exits without stderr.
pub const COMMAND_FAILED_EMPTY_STDERR_MESSAGE: &str = "command exited unsuccessfully";
/// Time limit of one bounded command, in seconds.
pub const COMMAND_TIMEOUT_SECONDS: u64 = 30;
/// Timeout of one reachability probe attempt, in seconds.
pub const REACHABILITY_PROBE_TIMEOUT_SECONDS: u64 = 3;
/// Milliseconds in one second.
pub const MILLISECONDS_PER_SECOND: u64 = 1000;
/// Program of the fixed IPv4 ping reachability probe.
pub const PING_COMMAND: &str = "ping";
/// Program of the fixed IPv6 ping reachability probe.
pub const PING6_COMMAND: &str = "ping6";
/// Option passing the echo request count to ping.
pub const PING_COUNT_OPTION: &str = "-c";
/// Echo request count passed to ping.
pub const PING_COUNT_ARGUMENT: &str = "1";
/// Option bounding how long ping waits for a reply.
pub const PING_WAIT_OPTION: &str = "-W";
/// Ping wait value on platforms whose wait option takes milliseconds.
pub const PING_WAIT_MILLISECONDS: u64 =
    REACHABILITY_PROBE_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND;
/// Failure message prefix when a command exceeds its time limit.
pub const COMMAND_TIMEOUT_MESSAGE_PREFIX: &str = "command timed out";
/// Poll interval while waiting for a bounded process to exit, in milliseconds.
pub const COMMAND_PROCESS_POLL_INTERVAL_MILLISECONDS: u64 = 10;
/// Error message when a spawned process lacks an expected output pipe.
pub const COMMAND_PIPE_MISSING_MESSAGE: &str = "command output pipe is missing";
/// Error message when an output pipe reader disconnects without a result.
pub const COMMAND_PIPE_READER_DISCONNECTED_MESSAGE: &str =
    "command output pipe reader disconnected";
/// Prefix of the display text of a failed command.
pub const COMMAND_FAILED_MESSAGE_PREFIX: &str = "command ";
/// Separator between the program name and failure detail in a failed command.
pub const COMMAND_FAILED_MESSAGE_SEPARATOR: &str = " failed: ";
/// Prefix of the display text of a command I/O error.
pub const COMMAND_IO_ERROR_PREFIX: &str = "command I/O error: ";
/// Message when every discovery source failed.
pub const DISCOVER_FAILED_MESSAGE: &str = "all host discovery sources failed";

/// Program reading the routing table with `netstat`.
pub const NETSTAT_COMMAND: &str = "netstat";
/// Argument of `netstat` printing the routing table as IP addresses.
pub const NETSTAT_ROUTE_ARGUMENT: &str = "-rn";
/// Program reading the macOS DNS configuration.
pub const SCUTIL_COMMAND: &str = "scutil";
/// Argument of `scutil` printing the DNS configuration.
pub const SCUTIL_DNS_ARGUMENT: &str = "--dns";
/// Program reading the ARP neighbour table.
pub const ARP_COMMAND: &str = "arp";
/// Program reading the IPv6 neighbour discovery table on macOS.
pub const NDP_COMMAND: &str = "ndp";
/// Argument of `arp` and `ndp` listing every neighbour numerically.
pub const DISCOVER_SHOW_ALL_ARGUMENT: &str = "-an";
/// Program reading routing and neighbour tables on Linux.
pub const IP_COMMAND: &str = "ip";
/// Arguments of `ip` printing IPv4 default routes.
pub const IP_ROUTE_DEFAULT_ARGUMENTS: [&str; 3] = ["route", "show", "default"];
/// Arguments of `ip` printing IPv6 default routes.
pub const IP6_ROUTE_DEFAULT_ARGUMENTS: [&str; 4] = ["-6", "route", "show", "default"];
/// Arguments of `ip` printing IPv4 neighbours.
pub const IP4_NEIGH_ARGUMENTS: [&str; 3] = ["-4", "neigh", "show"];
/// Arguments of `ip` printing IPv6 neighbours.
pub const IP6_NEIGH_ARGUMENTS: [&str; 3] = ["-6", "neigh", "show"];
/// Legacy program printing the IPv4 routing table on Linux.
pub const ROUTE_COMMAND: &str = "route";
/// Argument of `route` printing host names numerically.
pub const ROUTE_NUMERIC_ARGUMENT: &str = "-n";
/// Program reading the systemd-resolved DNS configuration.
pub const RESOLVECTL_COMMAND: &str = "resolvectl";
/// Argument of `resolvectl` printing resolver status.
pub const RESOLVECTL_STATUS_ARGUMENT: &str = "status";
/// Program printing the resolv.conf file.
pub const CAT_COMMAND: &str = "cat";
/// Path of the Linux resolver configuration file.
pub const RESOLV_CONF_PATH: &str = "/etc/resolv.conf";

/// Source label of macOS default gateways.
pub const DISCOVER_SOURCE_DEFAULT_GATEWAYS: &str = "default gateways";
/// Source label of Linux IPv4 default gateways.
pub const DISCOVER_SOURCE_IPV4_DEFAULT_GATEWAYS: &str = "IPv4 default gateways";
/// Source label of Linux IPv6 default gateways.
pub const DISCOVER_SOURCE_IPV6_DEFAULT_GATEWAYS: &str = "IPv6 default gateways";
/// Source label of DNS resolvers.
pub const DISCOVER_SOURCE_DNS_RESOLVERS: &str = "DNS resolvers";
/// Source label of IPv4 neighbours.
pub const DISCOVER_SOURCE_IPV4_NEIGHBOURS: &str = "IPv4 neighbours";
/// Source label of IPv6 neighbours.
pub const DISCOVER_SOURCE_IPV6_NEIGHBOURS: &str = "IPv6 neighbours";

/// Section label of the platform in human-readable discovery output.
pub const OUTPUT_DISCOVER_PLATFORM_LABEL: &str = "platform";
/// Section label of default gateways in human-readable discovery output.
pub const OUTPUT_DISCOVER_DEFAULT_GATEWAYS_LABEL: &str = "default_gateways";
/// Section label of DNS resolvers in human-readable discovery output.
pub const OUTPUT_DISCOVER_DNS_RESOLVERS_LABEL: &str = "dns_resolvers";
/// Section label of neighbours in human-readable discovery output.
pub const OUTPUT_DISCOVER_NEIGHBOURS_LABEL: &str = "neighbours";
/// Section label of warnings in human-readable discovery output.
pub const OUTPUT_DISCOVER_WARNINGS_LABEL: &str = "warnings";
/// Placeholder for an empty discovery section or a missing neighbour MAC.
pub const OUTPUT_DISCOVER_NONE_PLACEHOLDER: &str = "(none)";
/// Human-readable name of the macOS discovery platform.
pub const OUTPUT_DISCOVER_PLATFORM_MACOS: &str = "macos";
/// Human-readable name of the Linux discovery platform.
pub const OUTPUT_DISCOVER_PLATFORM_LINUX: &str = "linux";
/// Human-readable name of the IPv4 address family.
pub const OUTPUT_DISCOVER_FAMILY_IPV4: &str = "ipv4";
/// Human-readable name of the IPv6 address family.
pub const OUTPUT_DISCOVER_FAMILY_IPV6: &str = "ipv6";
/// Separator between failure details of one discovery source warning.
pub const DISCOVER_WARNING_FAILURE_SEPARATOR: &str = "; ";

/// Routing table section heading for IPv4 on macOS.
pub const DISCOVER_NETSTAT_INTERNET_SECTION: &str = "Internet:";
/// Routing table section heading for IPv6 on macOS.
pub const DISCOVER_NETSTAT_INTERNET6_SECTION: &str = "Internet6:";
/// Keyword of a default route row.
pub const DISCOVER_DEFAULT_ROUTE_KEYWORD: &str = "default";
/// Expire or scope marker of a permanent neighbour entry.
pub const DISCOVER_PERMANENT_KEYWORD: &str = "permanent";
/// Keyword before a gateway address in `ip route` output.
pub const DISCOVER_VIA_KEYWORD: &str = "via";
/// Keyword before an interface name in Linux network output.
pub const DISCOVER_DEV_KEYWORD: &str = "dev";
/// Keyword before a link-layer address in `ip neigh` output.
pub const DISCOVER_LLADDR_KEYWORD: &str = "lladdr";
/// Keyword before a link-layer address in `arp -an` output.
pub const DISCOVER_AT_KEYWORD: &str = "at";
/// Keyword before an interface name in `arp -an` output.
pub const DISCOVER_ON_KEYWORD: &str = "on";
/// Destination of the default row in legacy `route -n` output.
pub const DISCOVER_LEGACY_DEFAULT_DESTINATION: &str = "0.0.0.0";
/// Prefix of a `scutil --dns` nameserver field.
pub const DISCOVER_SCUTIL_NAMESERVER_PREFIX: &str = "nameserver[";
/// Suffix of the `scutil --dns` nameserver field index.
pub const DISCOVER_SCUTIL_NAMESERVER_SUFFIX: &str = "]";
/// Field label of DNS servers in `resolvectl status` output.
pub const DISCOVER_RESOLVECTL_DNS_SERVERS_PREFIX: &str = "DNS Servers:";
/// Field label of the current DNS server in `resolvectl status` output.
pub const DISCOVER_RESOLVECTL_CURRENT_DNS_SERVER_PREFIX: &str = "Current DNS Server:";
/// Keyword of a resolver line in `/etc/resolv.conf`.
pub const DISCOVER_RESOLV_CONF_NAMESERVER_KEYWORD: &str = "nameserver";
/// Comment markers ignored in `/etc/resolv.conf` and DNS field values.
pub const DISCOVER_RESOLV_CONF_COMMENT_MARKERS: [char; 2] = ['#', ';'];
/// Colon separating MAC octets, IPv6 hextets or a `scutil` value.
pub const DISCOVER_COLON_SEPARATOR: char = ':';
/// Character separating an IPv6 link-local zone suffix from its address.
pub const DISCOVER_IPV6_ZONE_SEPARATOR: char = '%';
/// Prefix of loopback interface names skipped in discovery.
pub const DISCOVER_LOOPBACK_INTERFACE_PREFIX: &str = "lo";
/// Prefix of AWDL interface names skipped in discovery.
pub const DISCOVER_AWDL_INTERFACE_PREFIX: &str = "awdl";
/// Prefix of LLW interface names skipped in discovery.
pub const DISCOVER_LLW_INTERFACE_PREFIX: &str = "llw";
/// Opening delimiter of an ARP neighbour address field.
pub const DISCOVER_ARP_ADDRESS_PREFIX: &str = "(";
/// Closing delimiter of an ARP neighbour address field.
pub const DISCOVER_ARP_ADDRESS_SUFFIX: &str = ")";
/// Number of colon-separated octets in a MAC address.
pub const DISCOVER_MAC_OCTET_COUNT: usize = 6;
/// Digit inserted before a single-digit MAC octet.
pub const DISCOVER_MAC_OCTET_PADDING_DIGIT: char = '0';

/// Human-readable prefix of a refreshed device line.
pub const OUTPUT_REFRESHED_PREFIX: &str = "refreshed";
/// Human-readable prefix of a failed device line.
pub const OUTPUT_REFRESH_FAILED_PREFIX: &str = "failed";

/// State file-name component that names the current directory.
pub const PATH_CURRENT_DIRECTORY: &str = ".";
/// State file-name component that names the parent directory.
pub const PATH_PARENT_DIRECTORY: &str = "..";
/// Backslash path separator rejected in state file names.
pub const PATH_BACKSLASH_SEPARATOR: char = '\\';

/// Message returned when the proxy directory is a symbolic link.
pub const PROXY_DIRECTORY_SYMLINK_MESSAGE: &str = "proxy directory must not be a symlink";
/// Random bytes appended to an atomic state temporary file name.
pub const STATE_FILE_TEMP_RANDOM_BYTES: usize = 8;
/// ADB mDNS service type accepted for probe targets.
pub const ADB_MDNS_SERVICE_TYPE: &str = "_adb-tls-connect._tcp";

/// Separator between a key and value in CLI arguments and query parameters.
pub const KEY_VALUE_SEPARATOR: &str = "=";
/// Path value that selects standard input for label files.
pub const STANDARD_INPUT_PATH: &str = "-";
/// Prefix of a usage error for a malformed `--label` argument.
pub const USAGE_INVALID_LABEL_ARGUMENT_PREFIX: &str = "invalid label argument: ";
/// Prefix of a usage error for a malformed `--metadata` argument.
pub const USAGE_INVALID_METADATA_ARGUMENT_PREFIX: &str = "invalid metadata argument: ";
/// Prefix of a usage error for a repeated `--metadata` filter key.
pub const USAGE_DUPLICATE_METADATA_FILTER_PREFIX: &str = "duplicate metadata filter: ";
/// Prefix of the error message when a node lookup query matches no node.
pub const NO_MATCH_QUERY_MESSAGE_PREFIX: &str = "no node matches query ";
/// Prefix of the error message when a metadata-filtered node lookup matches no
/// node.
pub const NO_MATCH_METADATA_MESSAGE_PREFIX: &str = "no node matches metadata filters ";
/// Separates the query from the metadata filters in a no-match error message.
pub const NO_MATCH_QUERY_AND_METADATA_SEPARATOR: &str = " and metadata filters ";
/// Prefix of a usage error for a malformed labels map file.
pub const USAGE_INVALID_LABELS_MAP_PREFIX: &str = "invalid labels map: ";
/// Usage error for a `check` invocation without labels input.
pub const USAGE_MISSING_LABELS_INPUT: &str = "check requires --labels or at least one --label";
/// Prefix of a usage error for an unusable change ID.
pub const USAGE_INVALID_CHANGE_ID_PREFIX: &str = "invalid change ID: ";
/// Human-readable output label of an error-severity violation.
pub const OUTPUT_SEVERITY_ERROR: &str = "error";
/// Human-readable output label of a warning-severity violation.
pub const OUTPUT_SEVERITY_WARNING: &str = "warning";

/// Separator between a human-readable output label and its value.
pub const OUTPUT_FIELD_LABEL_SEPARATOR: &str = ": ";
/// Separator between human-readable change blocks.
pub const OUTPUT_CHANGE_BLOCK_SEPARATOR: &str = "\n\n";
/// Label of the change ID line.
pub const OUTPUT_CHANGE_ID_LABEL: &str = "id";
/// Label of the change state line.
pub const OUTPUT_CHANGE_STATE_LABEL: &str = "state";
/// Label of the change intent line.
pub const OUTPUT_CHANGE_INTENT_LABEL: &str = "intent";
/// Label of the change actor line.
pub const OUTPUT_CHANGE_ACTOR_LABEL: &str = "actor";
/// Label of the change touch line.
pub const OUTPUT_CHANGE_TOUCH_LABEL: &str = "touch";
/// Label of the change opened-at line.
pub const OUTPUT_CHANGE_OPENED_LABEL: &str = "opened";
/// Label of the change expires-at line.
pub const OUTPUT_CHANGE_EXPIRES_LABEL: &str = "expires";
/// Label of the change closed-at line.
pub const OUTPUT_CHANGE_CLOSED_LABEL: &str = "closed";
/// Label of an overridden change ID line.
pub const OUTPUT_CHANGE_OVERRIDE_LABEL: &str = "override";
/// Label of the override reason line.
pub const OUTPUT_CHANGE_OVERRIDE_REASON_LABEL: &str = "override_reason";
/// Human-readable label of the open change state.
pub const OUTPUT_CHANGE_STATE_OPEN: &str = "open";
/// Human-readable label of the closed change state.
pub const OUTPUT_CHANGE_STATE_CLOSED: &str = "closed";
/// Human-readable label of the abandoned change state.
pub const OUTPUT_CHANGE_STATE_ABANDONED: &str = "abandoned";
/// Label of the blast-radius section in human-readable change output.
pub const OUTPUT_CHANGE_BLAST_RADIUS_LABEL: &str = "blast_radius";
/// Label of one blast-radius source in human-readable change output.
pub const OUTPUT_CHANGE_BLAST_RADIUS_SOURCE_LABEL: &str = "source";

/// Prefix of the conflict ID list appended to a problem message.
pub const PROBLEM_CONFLICTS_PREFIX: &str = " (conflicts: ";
/// Separator between conflict IDs in an error message.
pub const PROBLEM_CONFLICTS_SEPARATOR: &str = ", ";
/// Suffix of the conflict list appended to a problem message.
pub const PROBLEM_CONFLICTS_SUFFIX: &str = ")";

/// Placeholder of a change ID in change endpoint path templates.
pub const CHANGE_ID_PATH_PLACEHOLDER: &str = "{id}";

/// Error message when a server URL cannot carry path segments.
pub const SERVER_URL_CANNOT_BE_BASE_MESSAGE: &str = "server URL cannot be a base";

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
/// Failure message used when a probe command exits without stderr.
pub const PROBE_COMMAND_FAILED_EMPTY_STDERR_MESSAGE: &str = "command exited unsuccessfully";
/// Time limit of one probe command, in seconds.
pub const PROBE_COMMAND_TIMEOUT_SECONDS: u64 = 30;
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
/// Ping wait value on platforms whose wait option takes seconds.
pub const PING_WAIT_SECONDS: u64 = REACHABILITY_PROBE_TIMEOUT_SECONDS;
/// Ping wait value on platforms whose wait option takes milliseconds.
pub const PING_WAIT_MILLISECONDS: u64 =
    REACHABILITY_PROBE_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND;
/// Failure message prefix when a probe command exceeds its time limit.
pub const PROBE_COMMAND_TIMEOUT_MESSAGE_PREFIX: &str = "probe command timed out";
/// Poll interval while waiting for a bounded probe process to exit, in
/// milliseconds.
pub const PROBE_PROCESS_POLL_INTERVAL_MILLISECONDS: u64 = 10;
/// Error message when a spawned probe process lacks an expected output pipe.
pub const PROBE_PIPE_MISSING_MESSAGE: &str = "probe output pipe is missing";
/// Error message when a probe output pipe reader disconnects without a result.
pub const PROBE_PIPE_READER_DISCONNECTED_MESSAGE: &str = "probe output pipe reader disconnected";

/// Timeout used by bounded probe command unit tests, in milliseconds.
#[cfg(test)]
pub const PROBE_TEST_TIMEOUT_MILLISECONDS: u64 = 200;
/// Timeout used by successful bounded probe command unit tests, in
/// milliseconds.
#[cfg(test)]
pub const PROBE_TEST_COMPLETION_TIMEOUT_MILLISECONDS: u64 = 10_000;
/// Shell program used by bounded probe command unit tests.
#[cfg(test)]
pub const PROBE_TEST_SHELL_PROGRAM: &str = "/bin/sh";
/// Flag that passes a command string to the probe test shell.
#[cfg(test)]
pub const PROBE_TEST_SHELL_COMMAND_FLAG: &str = "-c";
/// Shell script printing success output in probe timeout unit tests.
#[cfg(test)]
pub const PROBE_TEST_SUCCESS_SCRIPT: &str = "printf 'bounded-probe-success'";
/// Output expected from the probe timeout success script.
#[cfg(test)]
pub const PROBE_TEST_SUCCESS_OUTPUT: &str = "bounded-probe-success";
/// Shell script hanging longer than the probe timeout.
#[cfg(test)]
pub const PROBE_TEST_HUNG_SCRIPT: &str = "sleep 5";
/// Shell script whose background descendant keeps the output pipe open.
#[cfg(test)]
pub const PROBE_TEST_DESCENDANT_SCRIPT: &str = "sleep 5 &";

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

/// Separates a field label from its value in human-readable change output.
pub const OUTPUT_CHANGE_FIELD_LABEL_SEPARATOR: &str = ": ";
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

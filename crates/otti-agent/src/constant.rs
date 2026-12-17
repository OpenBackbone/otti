//! Constants of the crate.

use bollard::ClientVersion;
use otti_api::Liveness;

/// Format version of the agent YAML configuration file.
pub const AGENT_CONFIG_FORMAT: u32 = 1;

/// Default interval between heartbeats, in seconds.
pub const DEFAULT_HEARTBEAT_INTERVAL_SECONDS: u32 = 15;
/// Default interval between full snapshots, in seconds.
pub const DEFAULT_SNAPSHOT_INTERVAL_SECONDS: u32 = 300;

/// Application name used to derive the default state directory.
pub const APP_NAME: &str = "otti-agent";
/// Top-level domain paired with the application name for the state directory.
pub const APP_TOP_LEVEL_DOMAIN: &str = "io";
/// Author paired with the application name for the state directory.
pub const APP_AUTHOR: &str = "OpenBackbone";

/// File name of the collect token inside the state directory.
pub const COLLECT_TOKEN_FILE_NAME: &str = "collect.token";
/// File name of the persisted weak reporter identity inside the state directory.
pub const IDENTITY_FILE_NAME: &str = "identity";
/// Suffix of a temporary file used while atomically replacing a state file.
pub const STATE_FILE_TEMP_SUFFIX: &str = ".tmp";
/// Permission mode of a private state file.
pub const PRIVATE_FILE_MODE: u32 = 0o600;
/// Permission mode of a private state directory.
pub const PRIVATE_DIRECTORY_MODE: u32 = 0o700;
/// Mask selecting permission bits from a file mode.
pub const PERMISSION_BITS_MASK: u32 = 0o777;

/// Random bytes in a persisted weak reporter identity.
pub const WEAK_IDENTITY_BYTES: usize = 16;

/// Metadata key carrying the agent platform on the self subject node.
pub const AGENT_PLATFORM_METADATA_KEY: &str = "agent.platform";
/// Platform metadata value on Linux.
pub const PLATFORM_LINUX: &str = "linux";
/// Platform metadata value on macOS.
pub const PLATFORM_MACOS: &str = "macos";

/// Prefix of a native service node's child key.
pub const NATIVE_SERVICE_KEY_PREFIX: &str = "service:";

/// Linux path of the machine ID file.
pub const LINUX_MACHINE_ID_PATH: &str = "/etc/machine-id";
/// Linux path of the SMBIOS system UUID file.
pub const LINUX_SMBIOS_UUID_PATH: &str = "/sys/class/dmi/id/product_uuid";
/// Linux sysfs directory holding one directory per network interface.
pub const LINUX_SYSFS_NETWORK_DIRECTORY: &str = "/sys/class/net";
/// File name of a network interface's MAC address inside its sysfs directory.
pub const LINUX_SYSFS_ADDRESS_FILE_NAME: &str = "address";
/// Name of the sysfs entry marking a network interface as device-backed.
pub const LINUX_SYSFS_DEVICE_ENTRY_NAME: &str = "device";
/// Name of the Linux loopback network interface.
pub const LINUX_LOOPBACK_INTERFACE_NAME: &str = "lo";

/// Program that prints the macOS IOPlatformExpertDevice properties.
pub const IOREG_COMMAND: &str = "ioreg";
/// Arguments passed to `ioreg` to print the platform expert device.
pub const IOREG_ARGUMENTS: [&str; 3] = ["-rd1", "-c", "IOPlatformExpertDevice"];
/// Property key holding the macOS hardware UUID in `ioreg` output.
pub const IOREG_PLATFORM_UUID_KEY: &str = "IOPlatformUUID";
/// Separator between a property key and its value in `ioreg` output.
pub const IOREG_KEY_VALUE_SEPARATOR: char = '=';
/// Quote character around property keys and values in `ioreg` output.
pub const IOREG_QUOTE: char = '"';

/// Program that prints the macOS network interface configuration.
pub const IFCONFIG_COMMAND: &str = "ifconfig";
/// Arguments passed to `ifconfig` to print every interface.
pub const IFCONFIG_ARGUMENTS: [&str; 1] = ["-a"];
/// Keyword prefixing the MAC address of a macOS interface.
pub const IFCONFIG_ETHER_KEYWORD: &str = "ether";
/// Flag marking a loopback interface in `ifconfig` output.
pub const IFCONFIG_LOOPBACK_FLAG: &str = "LOOPBACK";
/// Prefix of a macOS loopback interface name.
pub const IFCONFIG_LOOPBACK_PREFIX: &str = "lo";
/// Prefix of a macOS Ethernet interface name.
pub const IFCONFIG_ETHERNET_INTERFACE_PREFIX: &str = "en";
/// Separator between an interface name and its flags in `ifconfig` output.
pub const IFCONFIG_HEADER_FIELD_SEPARATOR: char = ':';
/// Leading space of an indented `ifconfig` output line.
pub const TEXT_INDENT_SPACE: char = ' ';
/// Leading tab of an indented `ifconfig` output line.
pub const TEXT_INDENT_TAB: char = '\t';

/// Header name carrying a bearer token on API requests.
pub const AUTHORIZATION_HEADER_NAME: &str = "Authorization";
/// Connect timeout of API requests, in seconds.
pub const API_CONNECT_TIMEOUT_SECONDS: u64 = 5;
/// Global timeout of a complete API request, in seconds.
pub const API_GLOBAL_TIMEOUT_SECONDS: u64 = 10;
/// Per-read timeout of API response bodies, in seconds.
pub const API_READ_TIMEOUT_SECONDS: u64 = 8;
/// User agent sent with API requests.
pub const AGENT_USER_AGENT: &str = concat!("otti-agent/", env!("CARGO_PKG_VERSION"));
/// Maximum redirects an agent API request follows, so bearer tokens never
/// leave the configured origin.
pub const API_MAX_REDIRECTS: u32 = 0;

/// Maximum heartbeat interval jitter, in percent of the configured interval.
pub const HEARTBEAT_JITTER_PERCENT: u16 = 20;

/// Prefix of a collector failure logged to stderr.
pub const COLLECTOR_ERROR_LOG_PREFIX: &str = "otti-agent collector error: ";
/// Prefix of a transient API failure logged to stderr.
pub const API_ERROR_LOG_PREFIX: &str = "otti-agent API error: ";
/// Prefix of an API request rejection logged to stderr.
pub const API_REJECTED_LOG_PREFIX: &str = "otti-agent API rejected: ";

/// First lowercase hex letter byte.
pub const LOWERCASE_HEX_FIRST_BYTE: u8 = b'a';
/// Last lowercase hex letter byte.
pub const LOWERCASE_HEX_LAST_BYTE: u8 = b'f';

/// Prefix of an API error message carrying the HTTP status.
pub const HTTP_ERROR_MESSAGE_PREFIX: &str = "HTTP ";
/// Separator between an HTTP status and a problem code in an error message.
pub const HTTP_ERROR_STATUS_SEPARATOR: &str = " ";
/// Separator between a problem code and its detail in an error message.
pub const PROBLEM_CODE_DETAIL_SEPARATOR: &str = ": ";
/// Prefix of a message when an API request could not be sent.
pub const API_REQUEST_FAILED_PREFIX: &str = "request to ";
/// Separator between the API request URL and its failure cause.
pub const API_REQUEST_FAILED_SEPARATOR: &str = " failed: ";
/// Prefix of a message when reading an API response body failed.
pub const API_RESPONSE_READ_FAILED_PREFIX: &str = "failed to read response body: ";
/// Prefix of a message when an API response body is not valid JSON.
pub const API_INVALID_RESPONSE_JSON_PREFIX: &str = "invalid JSON response: ";

/// Liveness of a node that runs as a single instance.
pub const SINGLE_NODE_LIVENESS: Liveness = Liveness {
    running: true,
    replicas: 1,
    running_replicas: 1,
};

/// Field name of the heartbeat interval in config validation errors.
pub const HEARTBEAT_INTERVAL_FIELD_NAME: &str = "heartbeat_interval_seconds";
/// Field name of the snapshot interval in config validation errors.
pub const SNAPSHOT_INTERVAL_FIELD_NAME: &str = "snapshot_interval_seconds";

/// Full percent used to scale jittered durations.
pub const PERCENT_MAX: u16 = 100;
/// Scheme of plain HTTP server URLs.
pub const HTTP_SCHEME: &str = "http";
/// Scheme of HTTPS server URLs.
pub const HTTPS_SCHEME: &str = "https";
/// Path segment separator used when appending endpoint paths to a base URL.
pub const URL_PATH_SEPARATOR: char = '/';

/// First HTTP status code treated as success.
pub const HTTP_STATUS_SUCCESS_MIN: u16 = 200;
/// First HTTP status code after the success range.
pub const HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE: u16 = 300;
/// HTTP status code of an unauthorized response.
pub const HTTP_STATUS_UNAUTHORIZED: u16 = 401;
/// HTTP status code of a forbidden response.
pub const HTTP_STATUS_FORBIDDEN: u16 = 403;
/// First HTTP status code in the client error range.
pub const HTTP_STATUS_CLIENT_ERROR_MIN: u16 = 400;
/// First HTTP status code after the client error range.
pub const HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE: u16 = 500;

/// Fallback problem title when an error body is not a valid RFC 9457 problem.
pub const FALLBACK_PROBLEM_TITLE: &str = "HTTP error";
/// Fallback problem code when an error body is not a valid RFC 9457 problem.
pub const FALLBACK_PROBLEM_CODE: &str = "http_error";

/// Error message when a state path exists but is not a directory.
pub const STATE_PATH_NOT_DIRECTORY_MESSAGE: &str = "state path is not a directory";
/// Error message when an atomic state file path has no file name.
pub const STATE_FILE_NAME_MISSING_MESSAGE: &str = "state file path has no file name";

/// Default Unix socket path of the local Docker daemon.
pub const DEFAULT_DOCKER_SOCKET_PATH: &str = "/var/run/docker.sock";

/// Prefix of a Compose service node's child key.
pub const CONTAINER_KEY_PREFIX: &str = "container:";
/// Separator between the Compose project and service in a service node key.
pub const CONTAINER_KEY_SEPARATOR: &str = "/";

/// Docker label holding a container's Compose project name.
pub const COMPOSE_PROJECT_LABEL: &str = "com.docker.compose.project";
/// Docker label holding a container's Compose service name.
pub const COMPOSE_SERVICE_LABEL: &str = "com.docker.compose.service";
/// Docker label marking a one-off Compose container.
pub const COMPOSE_ONE_OFF_LABEL: &str = "com.docker.compose.oneoff";
/// Label value marking a one-off Compose container.
pub const COMPOSE_ONE_OFF_TRUE_VALUE: &str = "True";
/// Docker label holding the sibling services a Compose service depends on.
pub const COMPOSE_DEPENDS_ON_LABEL: &str = "com.docker.compose.depends_on";
/// Separator between entries in the Compose `depends_on` label.
pub const COMPOSE_DEPENDS_ON_ENTRY_SEPARATOR: char = ',';
/// Separator between fields of an entry in the Compose `depends_on` label.
pub const COMPOSE_DEPENDS_ON_FIELD_SEPARATOR: char = ':';

/// Metadata key holding the image of a Compose service's deterministic replica.
pub const DOCKER_IMAGE_METADATA_KEY: &str = "docker.image";
/// Docker container state name reported while a container runs.
pub const DOCKER_CONTAINER_STATE_RUNNING: &str = "running";
/// Docker event type emitted for container lifecycle events.
pub const DOCKER_EVENT_TYPE_CONTAINER: &str = "container";
/// Container event actions that can change Compose services or their state.
pub const DOCKER_RESYNC_EVENT_ACTIONS: [&str; 10] = [
    "create", "start", "stop", "die", "destroy", "rename", "update", "pause", "unpause", "restart",
];

/// Major version number of the Docker Engine API used by the agent.
const DOCKER_API_MAJOR_VERSION: usize = 1;
/// Minor version number of the Docker Engine API used by the agent.
const DOCKER_API_MINOR_VERSION: usize = 44;
/// Docker Engine API version used for every bollard request.
pub const DOCKER_API_VERSION: ClientVersion = ClientVersion {
    major_version: DOCKER_API_MAJOR_VERSION,
    minor_version: DOCKER_API_MINOR_VERSION,
};

/// Timeout of Docker daemon requests over the local socket, in seconds.
pub const DOCKER_REQUEST_TIMEOUT_SECONDS: u64 = 10;
/// Name of the worker thread that owns the Docker client runtime.
pub const DOCKER_WORKER_THREAD_NAME: &str = "otti-docker-collector";
/// Base delay before a dropped Docker event stream reconnects, in seconds.
pub const DOCKER_EVENT_RECONNECT_DELAY_SECONDS: u64 = 5;
/// Maximum delay between Docker event stream reconnect attempts, in seconds.
pub const DOCKER_EVENT_RECONNECT_MAX_DELAY_SECONDS: u64 = 60;
/// Multiplier applied to the reconnect delay after each failed attempt.
pub const DOCKER_EVENT_RECONNECT_BACKOFF_MULTIPLIER: u32 = 2;
/// Interval between repeated failure logs while the Docker event stream stays down.
pub const DOCKER_EVENT_FAILURE_LOG_INTERVAL_SECONDS: u64 = 60;
/// Events filter key selecting Docker event object types.
pub const DOCKER_EVENT_FILTER_TYPE_KEY: &str = "type";
/// Separator between a Docker event action name and its detail suffix.
pub const DOCKER_EVENT_ACTION_DETAIL_SEPARATOR: char = ':';
/// Capacity of the rescan trigger channel from event watchers to the loop.
pub const RESCAN_CHANNEL_CAPACITY: usize = 4;
/// Error when the Docker socket path cannot be represented as UTF-8.
pub const DOCKER_SOCKET_PATH_UTF8_MESSAGE: &str = "Docker socket path is not valid UTF-8";
/// Prefix of a Docker daemon connection failure.
pub const DOCKER_CONNECT_ERROR_PREFIX: &str = "cannot connect to Docker daemon: ";
/// Prefix of a Docker container listing failure.
pub const DOCKER_LIST_ERROR_PREFIX: &str = "cannot list Docker containers: ";
/// Prefix of a Docker event stream failure.
pub const DOCKER_EVENT_ERROR_PREFIX: &str = "Docker event stream error: ";
/// Prefix of a Docker worker thread startup failure.
pub const DOCKER_WORKER_START_ERROR_PREFIX: &str = "cannot start Docker worker thread: ";
/// Prefix of a Docker worker runtime startup failure.
pub const DOCKER_RUNTIME_START_ERROR_PREFIX: &str = "cannot start Docker worker runtime: ";
/// Error when the Docker worker thread is no longer running.
pub const DOCKER_WORKER_STOPPED_MESSAGE: &str = "Docker collector worker stopped";
/// Log message when an agent background blocking task stops unexpectedly.
pub const AGENT_BACKGROUND_TASK_STOPPED_MESSAGE: &str =
    "agent background task stopped unexpectedly";

/// Default program that lists and controls VMware Fusion VMs.
pub const VMRUN_COMMAND: &str = "vmrun";
/// Arguments passed to `vmrun` to list running VMware Fusion VMs.
pub const VMRUN_FUSION_LIST_ARGUMENTS: [&str; 3] = ["-T", "fusion", "list"];
/// Header line prefix of `vmrun -T fusion list` output.
pub const VMRUN_LIST_HEADER_PREFIX: &str = "Total running VMs:";

/// Prefix of a virtual machine node's child key.
pub const VM_KEY_PREFIX: &str = "vm:";

/// `.vmx` key holding the VM display name.
pub const VMX_DISPLAY_NAME_KEY: &str = "displayName";
/// `.vmx` key holding the raw SMBIOS system UUID.
pub const VMX_UUID_BIOS_KEY: &str = "uuid.bios";
/// `.vmx` key prefix holding a NIC index.
pub const VMX_ETHERNET_KEY_PREFIX: &str = "ethernet";
/// `.vmx` key suffix of a NIC's assigned MAC address.
pub const VMX_ADDRESS_KEY_SUFFIX: &str = ".address";
/// `.vmx` key suffix of a NIC's generated MAC address.
pub const VMX_GENERATED_ADDRESS_KEY_SUFFIX: &str = ".generatedAddress";
/// Separator between a `.vmx` key and its value.
pub const VMX_KEY_VALUE_SEPARATOR: char = '=';
/// Quote character wrapping a `.vmx` value.
pub const VMX_VALUE_QUOTE: char = '"';
/// Prefix byte of a `|HH` escape in a `.vmx` `displayName` value.
pub const VMX_ESCAPE_PREFIX: u8 = b'|';
/// Number of ASCII hex digits after [`VMX_ESCAPE_PREFIX`] in a `.vmx` escape.
pub const VMX_ESCAPE_HEX_DIGITS: usize = 2;
/// Length in bytes of one complete `.vmx` `|HH` escape.
pub const VMX_ESCAPE_LENGTH: usize = 1 + VMX_ESCAPE_HEX_DIGITS;
/// Radix of the hex digits in a `.vmx` `|HH` escape.
pub const VMX_ESCAPE_HEX_RADIX: u32 = 16;
/// Bytes in a raw SMBIOS wire-order UUID.
pub const SMBIOS_WIRE_UUID_BYTES: usize = 16;

/// File extension of VMware Fusion virtual machine configuration files.
pub const VMX_FILE_EXTENSION: &str = "vmx";
/// Comment line prefix in a `.vmx` file.
pub const VMX_COMMENT_PREFIX: char = '#';
/// Separator between the raw SMBIOS UUID bytes in a `.vmx` `uuid.bios` value.
pub const SMBIOS_WIRE_UUID_BYTE_SEPARATOR: char = '-';
/// Hex characters in one byte of a raw SMBIOS UUID value.
pub const SMBIOS_WIRE_UUID_TOKEN_LENGTH: usize = 2;
/// Radix of each hex byte in a raw SMBIOS UUID value.
pub const SMBIOS_WIRE_UUID_HEX_RADIX: u32 = 16;

/// Timeout of a `vmrun` command, in seconds.
pub const VMRUN_TIMEOUT_SECONDS: u64 = 10;
/// Interval between checks for a bounded `vmrun` child process to exit, in milliseconds.
pub const VMRUN_POLL_INTERVAL_MILLISECONDS: u64 = 10;

/// Error detail when `vmrun` cannot be started.
pub const VMRUN_SPAWN_ERROR_PREFIX: &str = "cannot run vmrun: ";
/// Error detail when waiting for `vmrun` fails.
pub const VMRUN_WAIT_ERROR_PREFIX: &str = "cannot wait for vmrun: ";
/// Error detail when `vmrun` exceeds its timeout.
pub const VMRUN_TIMEOUT_ERROR_PREFIX: &str = "vmrun timed out after ";
/// Error detail when `vmrun` exits unsuccessfully.
pub const VMRUN_EXIT_ERROR_PREFIX: &str = "vmrun exited with status ";
/// Separator between a `vmrun` exit status and its trimmed stdout.
pub const VMRUN_EXIT_OUTPUT_SEPARATOR: &str = ": ";
/// Error detail when `vmrun` stdout is not UTF-8.
pub const VMRUN_OUTPUT_ENCODING_ERROR_PREFIX: &str = "vmrun output is not UTF-8: ";
/// Prefix of an error when `vmrun` lists two VMs with the same name.
pub const VMRUN_DUPLICATE_VM_ERROR_PREFIX: &str = "vmrun listed duplicate VM name: ";
/// Error detail when `vmrun` list output lacks its header.
pub const VMRUN_LIST_HEADER_ERROR: &str = "missing Total running VMs header";
/// Error detail when `vmrun` list output has a non-numeric count.
pub const VMRUN_LIST_COUNT_ERROR: &str = "invalid running VM count";
/// Error detail when `vmrun` list output lists a path that is not a `.vmx` file.
pub const VMRUN_LIST_PATH_ERROR: &str = "running VM path is not a .vmx file";
/// Error detail when the listed path count differs from the header count.
pub const VMRUN_LIST_COUNT_MISMATCH_ERROR: &str = "running VM count does not match listed paths";
/// Error detail prefix when a `.vmx` file cannot be read.
pub const VMX_FILE_READ_ERROR_PREFIX: &str = "cannot read vmx file: ";

/// Timeout used by bounded `vmrun` timeout unit tests, in milliseconds.
#[cfg(test)]
pub const VMRUN_TEST_TIMEOUT_MILLISECONDS: u64 = 100;
/// Timeout used by bounded `vmrun` non-timeout unit tests, in milliseconds;
/// generous so scheduler stalls under parallel test load do not fail them.
#[cfg(test)]
pub const VMRUN_TEST_COMPLETION_TIMEOUT_MILLISECONDS: u64 = 10_000;
/// Maximum prompt-return latency expected from a timed-out `vmrun` unit test, in milliseconds.
#[cfg(test)]
pub const VMRUN_TEST_PROMPT_RETURN_MILLISECONDS: u128 = 1000;
/// Shell program used by bounded `vmrun` unit tests.
#[cfg(test)]
pub const VMRUN_TEST_SHELL_PROGRAM: &str = "/bin/sh";
/// Flag that passes a command string to [`VMRUN_TEST_SHELL_PROGRAM`].
#[cfg(test)]
pub const VMRUN_TEST_SHELL_COMMAND_FLAG: &str = "-c";
/// Shell script that writes partial output and keeps a pipe open beyond the timeout.
#[cfg(test)]
pub const VMRUN_TEST_SLOW_SCRIPT: &str = "printf 'partial'; sleep 2";
/// Shell script that writes valid stdout.
#[cfg(test)]
pub const VMRUN_TEST_SUCCESS_SCRIPT: &str = "printf 'vmrun ok'";
/// Stdout expected from [`VMRUN_TEST_SUCCESS_SCRIPT`].
#[cfg(test)]
pub const VMRUN_TEST_SUCCESS_OUTPUT: &str = "vmrun ok";
/// Shell script that writes bytes that are not UTF-8.
#[cfg(test)]
pub const VMRUN_TEST_INVALID_UTF8_SCRIPT: &str = "printf '\\377'";
/// Shell script that exits immediately while a background child keeps the pipes open.
#[cfg(test)]
pub const VMRUN_TEST_BACKGROUND_SCRIPT: &str = "sleep 2 & printf ok";

//! Constants of the crate.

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
/// Name of the Linux loopback network interface.
pub const LINUX_LOOPBACK_INTERFACE_NAME: &str = "lo";

/// Program that prints the macOS IOPlatformExpertDevice properties.
pub const IOREG_COMMAND: &str = "ioreg";
/// Arguments passed to `ioreg` to print the platform expert device.
pub const IOREG_ARGUMENTS: [&str; 3] = ["-rd1", "-c", "IOPlatformExpertDevice"];
/// Property key holding the macOS hardware UUID in `ioreg` output.
pub const IOREG_PLATFORM_UUID_KEY: &str = "IOPlatformUUID";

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

/// Header name carrying a bearer token on API requests.
pub const AUTHORIZATION_HEADER_NAME: &str = "Authorization";
/// Connect timeout of API requests, in seconds.
pub const API_CONNECT_TIMEOUT_SECONDS: u64 = 10;
/// Read timeout of API requests, in seconds.
pub const API_READ_TIMEOUT_SECONDS: u64 = 30;
/// User agent sent with API requests.
pub const AGENT_USER_AGENT: &str = concat!("otti-agent/", env!("CARGO_PKG_VERSION"));
/// Maximum redirects an agent API request follows, so bearer tokens never
/// leave the configured origin.
pub const API_MAX_REDIRECTS: u32 = 0;

/// Maximum heartbeat interval jitter, in percent of the configured interval.
pub const HEARTBEAT_JITTER_PERCENT: u16 = 20;

/// Prefix of a collector failure logged to stderr.
pub const COLLECTOR_ERROR_LOG_PREFIX: &str = "otti-agent collector error: ";

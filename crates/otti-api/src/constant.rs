//! Constants of the crate.

/// The only report format this version accepts.
pub const REPORT_FORMAT: u32 = 1;

/// Key of the node identity HMAC. Fixed and public so the hash is specific to Otti.
pub const NODE_IDENTITY_KEY: &[u8] = b"otti-node-identity-v1";

/// systemd's placeholder in `/etc/machine-id` before the first boot.
pub const UNINITIALIZED_MACHINE_ID: &[u8] = b"uninitialized";

/// Hex characters kept from the HMAC in the node identity.
pub const NODE_IDENTITY_HEX_LENGTH: usize = 32;

/// Lowercase hex characters in a SHA-256 hash.
pub const SHA256_HEX_LENGTH: usize = 64;

/// Kind of a physical machine.
pub const NODE_KIND_MACHINE: &str = "machine";
/// Kind of a virtual machine.
pub const NODE_KIND_VM: &str = "vm";
/// Kind of one Compose service, however many replicas it has.
pub const NODE_KIND_CONTAINER: &str = "container";
/// Kind of a service that runs outside containers.
pub const NODE_KIND_SERVICE: &str = "service";
/// Kind of an agentless device reported by a proxy.
pub const NODE_KIND_DEVICE: &str = "device";
/// Kind of a public hostname.
pub const NODE_KIND_ROUTE: &str = "route";

/// Group of a hosted node that has no group of its own.
pub const DEFAULT_GROUP: &str = "default";

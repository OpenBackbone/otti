//! Constants of the crate.

/// The only report format this version accepts.
pub const REPORT_FORMAT: u32 = 1;

/// The key of `node_identity`. Fixed and public: it only makes the hash
/// specific to Otti, as systemd's machine-id guidance asks.
pub(crate) const NODE_IDENTITY_KEY: &[u8] = b"otti-node-identity-v1";

/// systemd's placeholder in `/etc/machine-id` before the first boot.
pub(crate) const UNINITIALIZED_MACHINE_ID: &[u8] = b"uninitialized";

/// Hex characters kept from the HMAC in `node_identity`.
pub(crate) const NODE_IDENTITY_HEX_LEN: usize = 32;

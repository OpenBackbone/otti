//! Constants of the crate.

/// The only report format this version accepts.
pub const REPORT_FORMAT: u32 = 1;

/// Key of the node identity HMAC. Fixed and public so the hash is specific to Otti.
pub const NODE_IDENTITY_KEY: &[u8] = b"otti-node-identity-v1";

/// systemd's placeholder in `/etc/machine-id` before the first boot.
pub const UNINITIALIZED_MACHINE_ID: &[u8] = b"uninitialized";

/// Hex characters kept from the HMAC in the node identity.
pub const NODE_IDENTITY_HEX_LENGTH: usize = 32;

//! Hashes shared by the server and the agent.

use crate::Report;

/// The key of [`node_identity`]. Fixed and public: it only makes the hash
/// specific to Otti, as systemd's machine-id guidance asks.
const NODE_IDENTITY_KEY: &[u8] = b"otti-node-identity-v1";

/// A machine ID that can't identify a node.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum IdentityError {
    /// Empty, or systemd's `uninitialized` placeholder.
    #[error("machine ID is empty or uninitialized")]
    Uninitialized,
}

/// SHA-256 (lowercase hex) of the report's canonical JSON (RFC 8785) without
/// `instance_id`, `seq` and `sent_at`, so an unchanged snapshot hashes the
/// same across agent restarts.
pub fn snapshot_hash(report: &Report) -> String {
    // Stub: names the crates the body will use.
    let _ = (serde_jcs::to_vec(report), sha2::Sha256::default());
    todo!()
}

/// `HMAC-SHA256(NODE_IDENTITY_KEY, machine_id)` as hex, first 32 characters.
///
/// `machine_id` is `/etc/machine-id` or macOS `IOPlatformUUID`, trimmed. The
/// raw ID never leaves the machine.
pub fn node_identity(machine_id: &[u8]) -> Result<String, IdentityError> {
    // Stub: names the crates the body will use.
    let _: Option<hmac::Hmac<sha2::Sha256>> = None;
    let _ = (machine_id, NODE_IDENTITY_KEY);
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_32_hex_chars_and_stable() {
        let a = node_identity(b"0123456789abcdef0123456789abcdef").unwrap();
        assert_eq!(a.len(), 32);
        assert!(
            a.bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        );
        assert_eq!(
            a,
            node_identity(b"0123456789abcdef0123456789abcdef").unwrap()
        );
    }

    #[test]
    fn identity_rejects_empty_and_uninitialized() {
        assert_eq!(node_identity(b""), Err(IdentityError::Uninitialized));
        assert_eq!(
            node_identity(b"uninitialized"),
            Err(IdentityError::Uninitialized)
        );
    }
}

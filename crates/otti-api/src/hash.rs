//! Hashes shared by the server and the agent.

use hmac::{Hmac, KeyInit, Mac};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::constant::{NODE_IDENTITY_HEX_LENGTH, NODE_IDENTITY_KEY, UNINITIALIZED_MACHINE_ID};
use crate::{Child, Report, Subject};

/// A machine ID that can't identify a node.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum IdentityError {
    /// Empty, or systemd's `uninitialized` placeholder.
    #[error("machine ID is empty or uninitialized")]
    Uninitialized,
}

/// The hashed part of a report: everything except `instance_id`, `sequence` and
/// `sent_at`.
#[derive(Serialize)]
struct Hashed<'a> {
    format: u32,
    ttl_seconds: Option<u32>,
    subject: &'a Subject,
    children: &'a [Child],
}

/// SHA-256 in lowercase hex of the report's canonical JSON without the
/// per-message fields, so an unchanged snapshot hashes the same across agent
/// restarts.
pub fn compute_snapshot_hash(report: &Report) -> String {
    let hashed = Hashed {
        format: report.format,
        ttl_seconds: report.ttl_seconds,
        subject: &report.subject,
        children: &report.children,
    };
    // Only strings, bools and u32 remain, so RFC 8785 serialization can't fail.
    let json = serde_jcs::to_vec(&hashed).expect("report serializes to canonical JSON");
    base16ct::lower::encode_string(&Sha256::digest(json))
}

/// HMAC-SHA256 of the machine ID as a truncated lowercase hex string, keeping
/// the raw ID on the machine.
pub fn derive_node_identity(machine_id: &[u8]) -> Result<String, IdentityError> {
    if machine_id.is_empty() || machine_id == UNINITIALIZED_MACHINE_ID {
        return Err(IdentityError::Uninitialized);
    }
    let mut mac =
        Hmac::<Sha256>::new_from_slice(NODE_IDENTITY_KEY).expect("HMAC takes any key length");
    mac.update(machine_id);
    let mut hex = base16ct::lower::encode_string(&mac.finalize().into_bytes());
    hex.truncate(NODE_IDENTITY_HEX_LENGTH);
    Ok(hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_32_hex_chars_and_stable() {
        let identity = derive_node_identity(b"0123456789abcdef0123456789abcdef").unwrap();
        assert_eq!(identity.len(), 32);
        assert!(
            identity
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        );
        assert_eq!(
            identity,
            derive_node_identity(b"0123456789abcdef0123456789abcdef").unwrap()
        );
    }

    #[test]
    fn identity_rejects_empty_and_uninitialized() {
        assert_eq!(derive_node_identity(b""), Err(IdentityError::Uninitialized));
        assert_eq!(
            derive_node_identity(b"uninitialized"),
            Err(IdentityError::Uninitialized)
        );
    }
}

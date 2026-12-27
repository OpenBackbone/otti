//! Node identities derive stably from a machine ID and reject IDs that can't
//! identify a machine.

use otti_api::constant::{NODE_IDENTITY_HEX_LENGTH, UNINITIALIZED_MACHINE_ID};
use otti_api::{IdentityError, derive_node_identity};
use otti_test_support::constant::TEST_MACHINE_ID;

#[test]
fn identity_is_lowercase_hex_of_fixed_length_and_stable() {
    let identity = derive_node_identity(TEST_MACHINE_ID.as_bytes()).unwrap();
    assert_eq!(identity.len(), NODE_IDENTITY_HEX_LENGTH);
    assert!(
        identity
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    );
    assert_eq!(
        identity,
        derive_node_identity(TEST_MACHINE_ID.as_bytes()).unwrap()
    );
}

#[test]
fn identity_rejects_empty_and_uninitialized() {
    assert_eq!(derive_node_identity(b""), Err(IdentityError::Uninitialized));
    assert_eq!(
        derive_node_identity(UNINITIALIZED_MACHINE_ID),
        Err(IdentityError::Uninitialized)
    );
}

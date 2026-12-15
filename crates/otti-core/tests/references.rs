//! Unit tests for `Reference::parse_reference`; inputs are named constants.

mod common;

use common::constant::*;
use otti_core::references::{Reference, ReferenceError};

#[test]
fn parses_kinded_references() {
    assert_eq!(
        Reference::parse_reference(REFERENCE_SERVICE),
        Ok(Reference::Svc {
            host: REFERENCE_HOST.to_owned(),
            group: REFERENCE_GROUP.to_owned(),
            name: REFERENCE_NAME.to_owned(),
        })
    );
    assert_eq!(
        Reference::parse_reference(REFERENCE_BARE_NODE),
        Ok(Reference::Ext {
            host: HOST_A.to_owned(),
            name: REFERENCE_BARE_NODE_NAME.to_owned(),
        })
    );
    assert_eq!(
        Reference::parse_reference(REFERENCE_HOST_NODE),
        Ok(Reference::Host {
            host: REFERENCE_HOST.to_owned(),
        })
    );
}

#[test]
fn parses_local_references() {
    assert_eq!(
        Reference::parse_reference(REFERENCE_LOCAL_NAME),
        Ok(Reference::Local {
            group: None,
            name: REFERENCE_NAME.to_owned(),
        })
    );
    assert_eq!(
        Reference::parse_reference(REFERENCE_LOCAL_GROUP_NAME),
        Ok(Reference::Local {
            group: Some(REFERENCE_GROUP.to_owned()),
            name: REFERENCE_NAME.to_owned(),
        })
    );
}

#[test]
fn rejects_malformed_references() {
    for raw in [
        REFERENCE_MALFORMED_THREE_SEGMENTS,
        REFERENCE_MALFORMED_SERVICE,
        REFERENCE_MALFORMED_EMPTY,
    ] {
        assert_eq!(
            Reference::parse_reference(raw),
            Err(ReferenceError::Malformed),
            "{raw}"
        );
    }
}

#[test]
fn rejects_unknown_kind() {
    assert_eq!(
        Reference::parse_reference(REFERENCE_UNKNOWN_KIND),
        Err(ReferenceError::UnknownKind)
    );
}

//! Wire format of reports: what agents may send and what the server rejects.

mod common;

use common::constant::*;
use otti_api::constant::SHA256_HEX_LENGTH;
use otti_api::{IdentityKey, Report, compute_snapshot_hash};

fn parse(json: &str) -> Report {
    serde_json::from_str(json).expect("valid report")
}

#[test]
fn identity_keys_are_externally_tagged() {
    let report = parse(REPORT_JSON);
    assert!(matches!(
        report.children[0].identity_keys[0],
        IdentityKey::SmbiosUuid(_)
    ));
    assert!(matches!(
        report.subject.identity_keys[0],
        IdentityKey::MacAddress(_)
    ));
}

#[test]
fn metadata_is_free_form_json() {
    let report = parse(REPORT_JSON);
    assert_eq!(
        report.children[1].metadata["docker.image"],
        serde_json::json!("app.example.test/web:1")
    );
}

#[test]
fn grandchildren_are_rejected() {
    assert!(serde_json::from_str::<Report>(REPORT_GRANDCHILD_JSON).is_err());
}

#[test]
fn unknown_fields_are_rejected() {
    assert!(serde_json::from_str::<Report>(REPORT_UNKNOWN_FIELD_JSON).is_err());
}

#[test]
fn snapshot_hash_ignores_instance_seq_and_clock() {
    let first = parse(REPORT_JSON);
    let restarted = parse(REPORT_RESTARTED_JSON);
    assert_ne!(
        (first.instance_id, first.sequence, first.sent_at),
        (restarted.instance_id, restarted.sequence, restarted.sent_at)
    );
    assert_eq!(
        compute_snapshot_hash(&first),
        compute_snapshot_hash(&restarted)
    );
    assert_eq!(compute_snapshot_hash(&first).len(), SHA256_HEX_LENGTH);
}

#[test]
fn snapshot_hash_changes_with_content() {
    let first = parse(REPORT_JSON);
    let mut changed = first.clone();
    changed.children.pop();
    assert_ne!(
        compute_snapshot_hash(&first),
        compute_snapshot_hash(&changed)
    );
}

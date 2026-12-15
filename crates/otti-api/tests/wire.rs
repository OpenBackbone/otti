//! Wire format of reports: what agents may send and what the server rejects.

use otti_api::{Child, Report, compute_snapshot_hash};

const REPORT: &str = include_str!("data/report.json");
const REPORT_GRANDCHILD: &str = include_str!("data/report_grandchild.json");
const REPORT_UNKNOWN_FIELD: &str = include_str!("data/report_unknown_field.json");
/// `report.json` from a restarted agent: new identity fields.
const REPORT_RESTARTED: &str = include_str!("data/report_restarted.json");

fn parse(json: &str) -> Report {
    serde_json::from_str(json).expect("valid report")
}

#[test]
fn children_are_externally_tagged() {
    let report = parse(REPORT);
    assert!(matches!(report.children[0], Child::Vm(_)));
    assert!(matches!(report.children[1], Child::Container(_)));
}

#[test]
fn grandchildren_are_rejected() {
    assert!(serde_json::from_str::<Report>(REPORT_GRANDCHILD).is_err());
}

#[test]
fn unknown_fields_are_rejected() {
    assert!(serde_json::from_str::<Report>(REPORT_UNKNOWN_FIELD).is_err());
}

#[test]
fn snapshot_hash_ignores_instance_seq_and_clock() {
    let first = parse(REPORT);
    let restarted = parse(REPORT_RESTARTED);
    assert_ne!(
        (first.instance_id, first.sequence, first.sent_at),
        (restarted.instance_id, restarted.sequence, restarted.sent_at)
    );
    assert_eq!(
        compute_snapshot_hash(&first),
        compute_snapshot_hash(&restarted)
    );
    assert_eq!(compute_snapshot_hash(&first).len(), 64);
}

#[test]
fn snapshot_hash_changes_with_content() {
    let first = parse(REPORT);
    let mut changed = first.clone();
    changed.children.pop();
    assert_ne!(
        compute_snapshot_hash(&first),
        compute_snapshot_hash(&changed)
    );
}

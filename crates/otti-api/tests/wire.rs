//! Wire format of reports: what agents may send and what the server rejects.

use otti_api::{Child, Report, snapshot_hash};

const REPORT: &str = include_str!("data/report.json");
const REPORT_GRANDCHILD: &str = include_str!("data/report_grandchild.json");
const REPORT_UNKNOWN_FIELD: &str = include_str!("data/report_unknown_field.json");
/// `report.json` from a restarted agent: new `instance_id`, `seq` and `sent_at`.
const REPORT_RESTARTED: &str = include_str!("data/report_restarted.json");

fn parse(json: &str) -> Report {
    serde_json::from_str(json).expect("valid report")
}

#[test]
fn children_are_externally_tagged() {
    let r = parse(REPORT);
    assert!(matches!(r.children[0], Child::Vm(_)));
    assert!(matches!(r.children[1], Child::Container(_)));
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
    let a = parse(REPORT);
    let b = parse(REPORT_RESTARTED);
    assert_ne!(
        (a.instance_id, a.seq, a.sent_at),
        (b.instance_id, b.seq, b.sent_at)
    );
    assert_eq!(snapshot_hash(&a), snapshot_hash(&b));
    assert_eq!(snapshot_hash(&a).len(), 64);
}

#[test]
fn snapshot_hash_changes_with_content() {
    let a = parse(REPORT);
    let mut b = a.clone();
    b.children.pop();
    assert_ne!(snapshot_hash(&a), snapshot_hash(&b));
}

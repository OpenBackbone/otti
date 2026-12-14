//! Wire format of reports: what agents may send and what the server rejects.

use otti_api::{Child, Report, snapshot_hash};

const REPORT: &str = r#"{
  "format": 1,
  "instance_id": "6f1c2c1e-0000-4000-8000-000000000001",
  "seq": 7,
  "sent_at": "2026-12-14T10:00:00Z",
  "ttl_s": null,
  "subject": {
    "name": "host-a", "kind": "machine", "identity_weak": false,
    "system_uuid": null, "macs": ["02:00:00:00:00:01"],
    "labels": {}, "services": [{"name": "sshd", "labels": {}}]
  },
  "children": [
    {"vm": {"local_id": "vm-a1.vmx", "name": "vm-a1", "running": true,
            "system_uuid": "564d0000-0000-0000-0000-000000000001", "macs": []}},
    {"container": {"labels": {"com.docker.compose.project": "app"},
                   "running": true, "replicas": 2, "running_replicas": 1}}
  ]
}"#;

fn report() -> Report {
    serde_json::from_str(REPORT).expect("valid report")
}

#[test]
fn children_are_externally_tagged() {
    let r = report();
    assert!(matches!(r.children[0], Child::Vm(_)));
    assert!(matches!(r.children[1], Child::Container(_)));
}

#[test]
fn grandchildren_are_rejected() {
    let bad = REPORT.replace(r#""macs": []}}"#, r#""macs": [], "children": []}}"#);
    assert_ne!(bad, REPORT);
    assert!(serde_json::from_str::<Report>(&bad).is_err());
}

#[test]
fn unknown_fields_are_rejected() {
    let bad = REPORT.replace(r#""seq": 7,"#, r#""seq": 7, "reporter": "host-b","#);
    assert!(serde_json::from_str::<Report>(&bad).is_err());
}

#[test]
fn snapshot_hash_ignores_instance_seq_and_clock() {
    let a = report();
    let mut b = a.clone();
    b.seq = 8;
    b.instance_id = uuid::Uuid::nil();
    b.sent_at = serde_json::from_str("\"2026-12-15T00:00:00Z\"").unwrap();
    assert_eq!(snapshot_hash(&a), snapshot_hash(&b));
    assert_eq!(snapshot_hash(&a).len(), 64);
}

#[test]
fn snapshot_hash_changes_with_content() {
    let a = report();
    let mut b = a.clone();
    b.children.pop();
    assert_ne!(snapshot_hash(&a), snapshot_hash(&b));
}

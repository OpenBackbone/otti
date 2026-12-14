//! Graph revision fixtures from Otti M1 (#100 step 11). Synthetic names only.

use std::collections::BTreeMap;

use otti_api::{
    NodeId, NodeState, REPORT_FORMAT, Report, ReporterId, Subject, SubjectKind, Timestamp,
};
use otti_core::config::Config;
use otti_core::revision::revision;
use otti_core::state::reporter_state;
use otti_core::store::{Inputs, Lease, LeaseFlag, StoredReport};
use uuid::Uuid;

fn ts(secs: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + time::Duration::seconds(secs))
}

fn inputs(last_seen_at: Timestamp) -> Inputs {
    let reporter = ReporterId("host-a".to_owned());
    let report = Report {
        format: REPORT_FORMAT,
        instance_id: Uuid::nil(),
        seq: 1,
        sent_at: last_seen_at,
        ttl_s: None,
        subject: Subject {
            name: "host-a".to_owned(),
            kind: SubjectKind::Machine,
            identity_weak: false,
            system_uuid: None,
            macs: Vec::new(),
            labels: BTreeMap::new(),
            services: Vec::new(),
        },
        children: Vec::new(),
    };
    Inputs {
        reports: vec![StoredReport {
            reporter: reporter.clone(),
            report,
            hash: "hash-a".to_owned(),
            received_at: last_seen_at,
        }],
        leases: Some(vec![Lease {
            reporter,
            instance_id: Uuid::nil(),
            last_seen_at,
            last_sent_at: last_seen_at,
            flag: LeaseFlag::None,
        }]),
        links: Vec::new(),
    }
}

fn states(inputs: &Inputs, now: Timestamp, config: &Config) -> Vec<(NodeId, NodeState)> {
    let leases_loaded = inputs.leases.is_some();
    inputs
        .reports
        .iter()
        .map(|r| {
            let lease = inputs
                .leases
                .as_ref()
                .and_then(|ls| ls.iter().find(|l| l.reporter == r.reporter));
            let state = reporter_state(lease, leases_loaded, now, ts(900), config);
            (NodeId(r.reporter.0.clone()), state)
        })
        .collect()
}

#[test]
fn revision_is_stable_for_equal_inputs() {
    let config = Config::default();
    let a = inputs(ts(1_000));
    let b = inputs(ts(1_000));
    let ra = revision(&a, &states(&a, ts(1_040), &config));
    let rb = revision(&b, &states(&b, ts(1_040), &config));
    assert_eq!(ra, rb);
    assert_eq!(ra.len(), 64);
    assert!(
        ra.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
}

#[test]
fn revision_changes_when_a_lease_expires() {
    let config = Config::default();
    let inputs = inputs(ts(1_000));
    let alive = states(&inputs, ts(1_040), &config);
    let expired = states(&inputs, ts(1_050), &config);
    assert_ne!(states(&inputs, ts(1_040), &config), expired);
    assert_ne!(
        revision(&inputs, &alive),
        revision(&inputs, &expired),
        "a state flip must change the revision"
    );
}

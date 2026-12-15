//! Graph revision fixtures from Otti M1 (#100 step 11). Synthetic names only.

mod common;

use common::constant::*;
use otti_api::{NodeId, NodeState, Report, ReporterId, Timestamp};
use otti_core::config::Config;
use otti_core::revision::revision;
use otti_core::state::reporter_state;
use otti_core::store::{Inputs, Lease, LeaseFlag, StoredReport};

fn ts(secs: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + time::Duration::seconds(secs))
}

fn inputs(last_seen_at: Timestamp) -> Inputs {
    let reporter = ReporterId(HOST_A.to_owned());
    let mut report: Report = serde_json::from_str(REPORT_JSON).expect("valid report fixture");
    report.sent_at = last_seen_at;
    let instance_id = report.instance_id;
    Inputs {
        reports: vec![StoredReport {
            reporter: reporter.clone(),
            report,
            hash: HASH_A.to_owned(),
            received_at: last_seen_at,
        }],
        leases: Some(vec![Lease {
            reporter,
            instance_id,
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
            let state = reporter_state(lease, leases_loaded, now, ts(T_SERVER_BOOT_S), config);
            (NodeId(r.reporter.0.clone()), state)
        })
        .collect()
}

#[test]
fn revision_is_stable_for_equal_inputs() {
    let config = Config::default();
    let a = inputs(ts(T0_S));
    let b = inputs(ts(T0_S));
    let ra = revision(&a, &states(&a, ts(T_HEARTBEAT_LATER_S), &config));
    let rb = revision(&b, &states(&b, ts(T_HEARTBEAT_LATER_S), &config));
    assert_eq!(ra, rb);
    assert_eq!(ra.len(), SHA256_HEX_LEN);
    assert!(
        ra.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
}

#[test]
fn revision_changes_when_a_lease_expires() {
    let config = Config::default();
    let inputs = inputs(ts(T0_S));
    let alive = states(&inputs, ts(T_HEARTBEAT_LATER_S), &config);
    let expired = states(&inputs, ts(T_AFTER_TTL_S), &config);
    assert_ne!(states(&inputs, ts(T_HEARTBEAT_LATER_S), &config), expired);
    assert_ne!(
        revision(&inputs, &alive),
        revision(&inputs, &expired),
        "a state flip must change the revision"
    );
}

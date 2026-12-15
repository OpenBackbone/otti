//! Graph revision fixtures from Otti M1 (#100 step 11). Synthetic names only.

mod common;

use common::constant::*;
use otti_api::constant::SHA256_HEX_LENGTH;
use otti_api::{NodeId, NodeState, Report, ReporterId, Timestamp};
use otti_core::config::Config;
use otti_core::revision::compute_revision;
use otti_core::state::derive_reporter_state;
use otti_core::store::{Inputs, Lease, LeaseFlag, StoredReport};

fn build_timestamp(seconds: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + time::Duration::seconds(seconds))
}

fn build_inputs(last_seen_at: Timestamp) -> Inputs {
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

fn build_states(inputs: &Inputs, now: Timestamp, config: &Config) -> Vec<(NodeId, NodeState)> {
    let leases_loaded = inputs.leases.is_some();
    inputs
        .reports
        .iter()
        .map(|report| {
            let lease = inputs.leases.as_ref().and_then(|leases| {
                leases
                    .iter()
                    .find(|lease| lease.reporter == report.reporter)
            });
            let state = derive_reporter_state(
                lease,
                leases_loaded,
                now,
                build_timestamp(T_SERVER_BOOT_SECONDS),
                config,
            );
            (NodeId(report.reporter.0.clone()), state)
        })
        .collect()
}

#[test]
fn revision_is_stable_for_equal_inputs() {
    let config = Config::default();
    let first = build_inputs(build_timestamp(T0_SECONDS));
    let second = build_inputs(build_timestamp(T0_SECONDS));
    let first_revision = compute_revision(
        &first,
        &build_states(&first, build_timestamp(T_HEARTBEAT_LATER_SECONDS), &config),
    );
    let second_revision = compute_revision(
        &second,
        &build_states(&second, build_timestamp(T_HEARTBEAT_LATER_SECONDS), &config),
    );
    assert_eq!(first_revision, second_revision);
    assert_eq!(first_revision.len(), SHA256_HEX_LENGTH);
    assert!(
        first_revision
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    );
}

#[test]
fn revision_changes_when_a_lease_expires() {
    let config = Config::default();
    let inputs = build_inputs(build_timestamp(T0_SECONDS));
    let alive = build_states(&inputs, build_timestamp(T_HEARTBEAT_LATER_SECONDS), &config);
    let expired = build_states(&inputs, build_timestamp(T_AFTER_TTL_SECONDS), &config);
    assert_ne!(
        build_states(&inputs, build_timestamp(T_HEARTBEAT_LATER_SECONDS), &config),
        expired
    );
    assert_ne!(
        compute_revision(&inputs, &alive),
        compute_revision(&inputs, &expired),
        "a state flip must change the revision"
    );
}

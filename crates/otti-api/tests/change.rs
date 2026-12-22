//! Wire format of coordination changes and problem details.

mod common;

use common::constant::*;
use otti_api::{
    BlastRadiusSource, Change, ChangeOpenRequest, ChangeOpenResponse, ChangeRenewRequest,
    ChangeState, ChangeTouch, EdgeKind, ImpactEntry, NodeId, PathStep, Problem, Timestamp,
};

fn build_change_open_request() -> ChangeOpenRequest {
    ChangeOpenRequest {
        intent: CHANGE_INTENT.to_owned(),
        actor: CHANGE_ACTOR.to_owned(),
        touches: vec![CHANGE_TOUCH.to_owned(), CHANGE_SECOND_TOUCH.to_owned()],
        lease_seconds: Some(CHANGE_LEASE_SECONDS),
        override_reason: Some(CHANGE_OVERRIDE_REASON.to_owned()),
    }
}

fn build_change() -> Change {
    let opened_at = Timestamp(time::OffsetDateTime::UNIX_EPOCH);
    Change {
        id: CHANGE_ID.to_owned(),
        intent: CHANGE_INTENT.to_owned(),
        actor: CHANGE_ACTOR.to_owned(),
        state: ChangeState::Open,
        touches: vec![ChangeTouch {
            text: CHANGE_TOUCH.to_owned(),
            node: NodeId(CHANGE_NODE_ID.to_owned()),
        }],
        owner_token_id: CHANGE_OWNER_TOKEN_ID.to_owned(),
        opened_at,
        expires_at: opened_at,
        lease_seconds: CHANGE_LEASE_SECONDS,
        closed_at: None,
        override_reason: None,
        overrides: Vec::new(),
    }
}

#[test]
fn change_open_request_round_trips_with_every_field() {
    let request: ChangeOpenRequest =
        serde_json::from_str(CHANGE_OPEN_JSON).expect("valid change open request");
    assert_eq!(request, build_change_open_request());
    let text = serde_json::to_string(&request).expect("serializes");
    let round_tripped: ChangeOpenRequest = serde_json::from_str(&text).expect("valid request");
    assert_eq!(round_tripped, request);
}

#[test]
fn change_open_response_flattens_change_and_round_trips_blast_radius() {
    let response: ChangeOpenResponse =
        serde_json::from_str(CHANGE_OPEN_RESPONSE_JSON).expect("valid change open response");
    let opened_at = Timestamp(time::OffsetDateTime::UNIX_EPOCH);
    assert_eq!(response.change.id, CHANGE_ID);
    assert_eq!(response.change.intent, CHANGE_INTENT);
    assert_eq!(response.change.actor, CHANGE_ACTOR);
    assert_eq!(response.change.owner_token_id, CHANGE_OWNER_TOKEN_ID);
    assert_eq!(response.change.opened_at, opened_at);
    assert_eq!(
        response.blast_radius,
        vec![BlastRadiusSource {
            node: NodeId(CHANGE_NODE_ID.to_owned()),
            public_id: CHANGE_SOURCE_PUBLIC_ID.to_owned(),
            entries: vec![ImpactEntry {
                node: NodeId(CHANGE_ENTRY_NODE_ID.to_owned()),
                public_id: CHANGE_ENTRY_PUBLIC_ID.to_owned(),
                path: vec![PathStep {
                    edge: EdgeKind::DependsOn,
                    node: NodeId(CHANGE_ENTRY_NODE_ID.to_owned()),
                }],
            }],
        }]
    );

    let wire = serde_json::to_value(&response).expect("serializes");
    assert_eq!(
        wire.get(CHANGE_ID_KEY),
        Some(&serde_json::Value::String(CHANGE_ID.to_owned()))
    );
    assert!(wire.get(BLAST_RADIUS_KEY).is_some());
    let round_tripped: ChangeOpenResponse =
        serde_json::from_value(wire).expect("valid round-trip response");
    assert_eq!(round_tripped, response);
}

#[test]
fn change_open_request_rejects_unknown_fields() {
    assert!(serde_json::from_str::<ChangeOpenRequest>(CHANGE_OPEN_UNKNOWN_FIELD_JSON).is_err());
}

#[test]
fn change_renew_request_parses_and_rejects_unknown_fields() {
    let request: ChangeRenewRequest =
        serde_json::from_str(CHANGE_RENEW_JSON).expect("valid change renew request");
    assert_eq!(
        request,
        ChangeRenewRequest {
            lease_seconds: Some(CHANGE_RENEW_LEASE_SECONDS),
        }
    );
    assert!(serde_json::from_str::<ChangeRenewRequest>(CHANGE_RENEW_UNKNOWN_FIELD_JSON).is_err());
}

#[test]
fn change_states_use_snake_case() {
    for (state, expected) in [
        (ChangeState::Open, "open"),
        (ChangeState::Closed, "closed"),
        (ChangeState::Abandoned, "abandoned"),
    ] {
        let wire = serde_json::to_value(state).expect("serializes");
        assert_eq!(wire, serde_json::Value::String(expected.to_owned()));
    }
}

#[test]
fn change_round_trips_with_touches_and_overrides() {
    let mut change = build_change();
    change.overrides = vec![CHANGE_ID.to_owned()];
    let text = serde_json::to_string(&change).expect("serializes");
    let round_tripped: Change = serde_json::from_str(&text).expect("valid change");
    assert_eq!(round_tripped, change);
    assert_eq!(
        round_tripped.touches[0].node,
        NodeId(CHANGE_NODE_ID.to_owned())
    );
}

#[test]
fn problem_omits_empty_conflicts_and_reads_legacy_bodies() {
    let mut problem: Problem =
        serde_json::from_str(PROBLEM_LEGACY_JSON).expect("valid legacy problem");
    assert!(problem.conflicts.is_empty());
    let wire = serde_json::to_value(&problem).expect("serializes");
    assert!(wire.get("conflicts").is_none());

    problem.conflicts = vec![CHANGE_ID.to_owned()];
    let wire = serde_json::to_value(&problem).expect("serializes");
    assert_eq!(
        wire.get("conflicts"),
        Some(&serde_json::Value::Array(vec![serde_json::Value::String(
            CHANGE_ID.to_owned()
        )]))
    );
}

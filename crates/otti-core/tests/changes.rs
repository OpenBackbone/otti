//! Coordination changes: overlap, overrides, leases, persistence and schema.

mod common;

use std::path::PathBuf;

use common::constant::*;
use otti_api::{
    BlastRadiusSource, Change, ChangeOpenRequest, ChangeOpenResponse, ChangeState, ChangeTouch,
    EdgeKind, ImpactEntry, NodeId, PathStep, Report, ReporterId, Timestamp,
};
use otti_core::change::ChangeError;
use otti_core::config::{Config, InvalidConfig};
use otti_core::constant::{
    CHANGES_MIGRATION_SQL, CHANGES_SCHEMA_VERSION, CHILD_KEY_SEPARATOR,
    DEFAULT_CHANGE_LEASE_SECONDS, DEFAULT_MAX_CHANGE_LEASE_SECONDS,
    IDENTITY_LINK_NAMES_MIGRATION_SQL, IDENTITY_LINK_NAMES_SCHEMA_VERSION, INSERT_META_VALUE_SQL,
    MIGRATIONS_SQL, PRAGMA_USER_VERSION, SCHEMA_VERSION, SELECT_META_VALUE_SQL,
    SELECT_OPEN_CHANGE_NODES_SQL, SELECT_OPEN_CHANGE_OVERRIDES_SQL, SELECT_OPEN_CHANGES_SQL,
    TABLES, TOKENS_MIGRATION_SQL, UPDATE_CHANGE_EXPIRY_NANOSECONDS_SQL,
};
use otti_core::graph::build_model;
use otti_core::identifiers::build_node_id;
use otti_core::model::Model;
use otti_core::query::compute_blast_radius_sources;
use otti_core::revision::compute_change_revision;
use otti_core::store::{Inputs, Lease, LeaseFlag, Store, StoreError, StoredReport};
use tempfile::TempDir;

fn build_timestamp(seconds: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + time::Duration::seconds(seconds))
}

fn build_request(
    intent: &str,
    touches: &[&str],
    lease_seconds: Option<u32>,
    override_reason: Option<&str>,
) -> ChangeOpenRequest {
    ChangeOpenRequest {
        intent: intent.to_owned(),
        actor: CHANGE_ACTOR.to_owned(),
        touches: touches.iter().map(|touch| (*touch).to_owned()).collect(),
        lease_seconds,
        override_reason: override_reason.map(str::to_owned),
    }
}

fn build_host_report(without_database: bool) -> Report {
    let mut report: Report = serde_json::from_str(REPORT_HOST_JSON).expect("valid report fixture");
    if without_database {
        report.children.retain(|child| child.key != HOST_A_DB_KEY);
    }
    report
}

fn seed_store_with_host(store: &Store, now: Timestamp) -> ReporterId {
    let reporter = ReporterId(HOST_A.to_owned());
    store
        .put_report(&reporter, &build_host_report(false), now)
        .expect("store host report");
    reporter
}

fn open_change_response(
    store: &Store,
    request: &ChangeOpenRequest,
    owner_token_id: &str,
    now: Timestamp,
) -> Result<ChangeOpenResponse, StoreError> {
    store.open_change(
        request,
        owner_token_id,
        now,
        build_timestamp(T_SERVER_BOOT_SECONDS),
    )
}

fn open_change(
    store: &Store,
    request: &ChangeOpenRequest,
    owner_token_id: &str,
    now: Timestamp,
) -> Result<Change, StoreError> {
    open_change_response(store, request, owner_token_id, now).map(|response| response.change)
}

fn build_host_model() -> Model {
    let report = build_host_report(false);
    let instance_id = report.instance_id;
    let reporter = ReporterId(HOST_A.to_owned());
    let now = build_timestamp(T0_SECONDS);
    let inputs = Inputs {
        reports: vec![StoredReport {
            reporter: reporter.clone(),
            report,
            hash: HASH_STORED.to_owned(),
            received_at: now,
        }],
        leases: Some(vec![Lease {
            reporter,
            instance_id,
            last_seen_at: now,
            last_sent_at: now,
            flag: LeaseFlag::None,
        }]),
        links: Vec::new(),
    };
    build_model(
        &inputs,
        now,
        build_timestamp(T_SERVER_BOOT_SECONDS),
        &Config::default(),
    )
}

fn build_host_node_id(child_key: Option<&str>) -> NodeId {
    build_node_id(&ReporterId(HOST_A.to_owned()), child_key)
}

fn build_open_request_with_actor(actor: &str, intent: &str, touches: &[&str]) -> ChangeOpenRequest {
    ChangeOpenRequest {
        actor: actor.to_owned(),
        ..build_request(intent, touches, None, None)
    }
}

fn build_revision_change(id: &str, state: ChangeState) -> Change {
    let opened_at = build_timestamp(T0_SECONDS);
    Change {
        id: id.to_owned(),
        intent: CHANGE_INTENT.to_owned(),
        actor: CHANGE_ACTOR.to_owned(),
        state,
        touches: vec![ChangeTouch {
            text: HOST_A_DB_PUBLIC_ID.to_owned(),
            node: NodeId(format!(
                "{}{}{}",
                HOST_A, CHILD_KEY_SEPARATOR, HOST_A_DB_KEY
            )),
        }],
        owner_token_id: CHANGE_OWNER_TOKEN_ID.to_owned(),
        opened_at,
        expires_at: build_timestamp(T_LATER_SECONDS),
        lease_seconds: DEFAULT_CHANGE_LEASE_SECONDS,
        closed_at: None,
        override_reason: None,
        overrides: Vec::new(),
    }
}

fn create_temp_database() -> (TempDir, PathBuf) {
    let directory = tempfile::tempdir().expect("create temp dir");
    let path = directory.path().join(DB_FILE_NAME);
    (directory, path)
}

fn unwrap_change_error(error: StoreError) -> ChangeError {
    match error {
        StoreError::Change(change_error) => change_error,
        other => panic!("expected change error, got {other:?}"),
    }
}

#[test]
fn open_change_resolves_touches_and_returns_open_change() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let reporter = seed_store_with_host(&store, now);
    let request = build_request(CHANGE_INTENT, &[HOST_A_DB_PUBLIC_ID], None, None);

    let response = open_change_response(&store, &request, CHANGE_OWNER_TOKEN_ID, now).unwrap();
    let change = &response.change;
    assert!(!change.id.is_empty());
    assert_eq!(change.intent, CHANGE_INTENT);
    assert_eq!(change.actor, CHANGE_ACTOR);
    assert_eq!(change.state, ChangeState::Open);
    assert_eq!(change.owner_token_id, CHANGE_OWNER_TOKEN_ID);
    assert_eq!(change.opened_at, now);
    assert_eq!(
        change.expires_at,
        build_timestamp(T0_SECONDS + i64::from(DEFAULT_CHANGE_LEASE_SECONDS))
    );
    assert_eq!(change.lease_seconds, DEFAULT_CHANGE_LEASE_SECONDS);
    assert_eq!(change.closed_at, None);
    assert_eq!(change.override_reason, None);
    assert!(change.overrides.is_empty());
    assert_eq!(
        change.touches,
        vec![ChangeTouch {
            text: HOST_A_DB_PUBLIC_ID.to_owned(),
            node: build_node_id(&reporter, Some(HOST_A_DB_KEY)),
        }]
    );
    let database_node = build_node_id(&reporter, Some(HOST_A_DB_KEY));
    let web_node = build_node_id(&reporter, Some(HOST_A_WEB_KEY));
    assert_eq!(
        response.blast_radius,
        vec![BlastRadiusSource {
            node: database_node,
            public_id: HOST_A_DB_PUBLIC_ID.to_owned(),
            entries: vec![ImpactEntry {
                node: web_node.clone(),
                public_id: HOST_A_WEB_PUBLIC_ID.to_owned(),
                path: vec![PathStep {
                    edge: EdgeKind::DependsOn,
                    node: web_node,
                }],
            }],
        }]
    );
}

#[test]
fn open_change_blast_radius_groups_sources_and_excludes_all_touched_roots() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);
    let database_node = build_host_node_id(Some(HOST_A_DB_KEY));
    let web_node = build_host_node_id(Some(HOST_A_WEB_KEY));
    let internal_web = web_node.0.clone();
    let request = build_request(
        CHANGE_INTENT,
        &[
            HOST_A_WEB_PUBLIC_ID,
            internal_web.as_str(),
            HOST_A_DB_PUBLIC_ID,
        ],
        None,
        None,
    );

    let response = open_change_response(&store, &request, CHANGE_OWNER_TOKEN_ID, now).unwrap();
    assert_eq!(
        response.blast_radius,
        vec![
            BlastRadiusSource {
                node: database_node,
                public_id: HOST_A_DB_PUBLIC_ID.to_owned(),
                entries: Vec::new(),
            },
            BlastRadiusSource {
                node: web_node,
                public_id: HOST_A_WEB_PUBLIC_ID.to_owned(),
                entries: Vec::new(),
            },
        ]
    );

    let conflict = open_change_response(
        &store,
        &build_request(CHANGE_INTENT_OTHER, &[HOST_A_WEB_PUBLIC_ID], None, None),
        CHANGE_OTHER_TOKEN_ID,
        now,
    )
    .unwrap_err();
    assert_eq!(
        unwrap_change_error(conflict),
        ChangeError::Conflict {
            conflicts: vec![response.change.id],
        }
    );
}

#[test]
fn open_change_blast_radius_entries_use_shortest_paths_sorted_by_public_id() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);
    let request = build_request(CHANGE_INTENT, &[HOST_A], None, None);

    let response = open_change_response(&store, &request, CHANGE_OWNER_TOKEN_ID, now).unwrap();
    let database_node = build_host_node_id(Some(HOST_A_DB_KEY));
    let web_node = build_host_node_id(Some(HOST_A_WEB_KEY));
    let vm_node = build_host_node_id(Some(HOST_A_VM_KEY));
    assert_eq!(
        response.blast_radius,
        vec![BlastRadiusSource {
            node: build_host_node_id(None),
            public_id: HOST_A.to_owned(),
            entries: vec![
                ImpactEntry {
                    node: database_node.clone(),
                    public_id: HOST_A_DB_PUBLIC_ID.to_owned(),
                    path: vec![PathStep {
                        edge: EdgeKind::Hosts,
                        node: database_node,
                    }],
                },
                ImpactEntry {
                    node: web_node.clone(),
                    public_id: HOST_A_WEB_PUBLIC_ID.to_owned(),
                    path: vec![PathStep {
                        edge: EdgeKind::Hosts,
                        node: web_node,
                    }],
                },
                ImpactEntry {
                    node: vm_node.clone(),
                    public_id: HOST_A_VM_PUBLIC_ID.to_owned(),
                    path: vec![PathStep {
                        edge: EdgeKind::Hosts,
                        node: vm_node,
                    }],
                },
            ],
        }]
    );
}

#[test]
fn compute_blast_radius_sources_skips_absent_roots_and_deduplicates() {
    let model = build_host_model();
    let database_node = build_host_node_id(Some(HOST_A_DB_KEY));
    let web_node = build_host_node_id(Some(HOST_A_WEB_KEY));
    let roots = vec![
        web_node.clone(),
        NodeId(MISSING_NODE_ID.to_owned()),
        database_node.clone(),
        web_node.clone(),
    ];

    let sources = compute_blast_radius_sources(&model, &roots);
    assert_eq!(
        sources,
        vec![
            BlastRadiusSource {
                node: database_node,
                public_id: HOST_A_DB_PUBLIC_ID.to_owned(),
                entries: Vec::new(),
            },
            BlastRadiusSource {
                node: web_node,
                public_id: HOST_A_WEB_PUBLIC_ID.to_owned(),
                entries: Vec::new(),
            },
        ]
    );
}

#[test]
fn compute_blast_radius_sources_reuses_impact_paths() {
    let model = build_host_model();
    let database_node = build_host_node_id(Some(HOST_A_DB_KEY));
    let web_node = build_host_node_id(Some(HOST_A_WEB_KEY));

    let sources = compute_blast_radius_sources(&model, std::slice::from_ref(&database_node));
    assert_eq!(
        sources,
        vec![BlastRadiusSource {
            node: database_node,
            public_id: HOST_A_DB_PUBLIC_ID.to_owned(),
            entries: vec![ImpactEntry {
                node: web_node.clone(),
                public_id: HOST_A_WEB_PUBLIC_ID.to_owned(),
                path: vec![PathStep {
                    edge: EdgeKind::DependsOn,
                    node: web_node,
                }],
            }],
        }]
    );
}

#[test]
fn open_change_rejects_empty_touches_and_blank_intent_or_actor() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);
    let cases = [
        (
            build_request(CHANGE_INTENT, &[], None, None),
            ChangeError::EmptyTouches,
        ),
        (
            build_request(BLANK_TEXT, &[HOST_A_DB_PUBLIC_ID], None, None),
            ChangeError::EmptyIntent,
        ),
        (
            build_open_request_with_actor(BLANK_TEXT, CHANGE_INTENT, &[HOST_A_DB_PUBLIC_ID]),
            ChangeError::EmptyActor,
        ),
    ];
    for (request, expected) in cases {
        let error = open_change(&store, &request, CHANGE_OWNER_TOKEN_ID, now).unwrap_err();
        assert_eq!(unwrap_change_error(error), expected);
    }
    assert!(store.list_open_changes(now).unwrap().is_empty());
}

#[test]
fn open_change_rejects_blank_override_reason_with_and_without_conflict() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);
    for reason in [EMPTY_TEXT, BLANK_TEXT] {
        let request = build_request(CHANGE_INTENT, &[HOST_A_DB_PUBLIC_ID], None, Some(reason));
        let error = open_change(&store, &request, CHANGE_OWNER_TOKEN_ID, now).unwrap_err();
        assert_eq!(unwrap_change_error(error), ChangeError::EmptyOverrideReason);
    }
    assert!(store.list_open_changes(now).unwrap().is_empty());

    let first = open_change(
        &store,
        &build_request(CHANGE_INTENT, &[HOST_A_DB_PUBLIC_ID], None, None),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    let conflicting_request = build_request(
        CHANGE_INTENT_OTHER,
        &[HOST_A_WEB_PUBLIC_ID],
        None,
        Some(BLANK_TEXT),
    );
    let error = open_change(&store, &conflicting_request, CHANGE_OTHER_TOKEN_ID, now).unwrap_err();
    assert_eq!(unwrap_change_error(error), ChangeError::EmptyOverrideReason);
    assert_eq!(store.list_open_changes(now).unwrap().len(), 1);

    let override_request = build_request(
        CHANGE_INTENT_OTHER,
        &[HOST_A_WEB_PUBLIC_ID],
        None,
        Some(CHANGE_OVERRIDE_REASON),
    );
    let second = open_change(&store, &override_request, CHANGE_OTHER_TOKEN_ID, now).unwrap();
    assert_eq!(
        second.override_reason.as_deref(),
        Some(CHANGE_OVERRIDE_REASON)
    );
    assert_eq!(second.overrides, vec![first.id.clone()]);
}

#[test]
fn open_change_rejects_overlap_with_conflicts_and_allows_disjoint() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);

    let first = open_change(
        &store,
        &build_request(CHANGE_INTENT, &[HOST_A_DB_PUBLIC_ID], None, None),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    let error = open_change(
        &store,
        &build_request(CHANGE_INTENT_OTHER, &[HOST_A_WEB_PUBLIC_ID], None, None),
        CHANGE_OTHER_TOKEN_ID,
        now,
    )
    .unwrap_err();
    assert_eq!(
        unwrap_change_error(error),
        ChangeError::Conflict {
            conflicts: vec![first.id.clone()],
        }
    );

    let disjoint = open_change(
        &store,
        &build_request(CHANGE_INTENT_OTHER, &[HOST_A_VM_PUBLIC_ID], None, None),
        CHANGE_OTHER_TOKEN_ID,
        now,
    )
    .unwrap();
    assert_eq!(disjoint.state, ChangeState::Open);
}

#[test]
fn open_change_override_records_overridden_changes() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);

    let first = open_change(
        &store,
        &build_request(CHANGE_INTENT, &[HOST_A_DB_PUBLIC_ID], None, None),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    let override_request = build_request(
        CHANGE_INTENT_OTHER,
        &[HOST_A_WEB_PUBLIC_ID],
        None,
        Some(CHANGE_OVERRIDE_REASON),
    );
    let second = open_change(&store, &override_request, CHANGE_OTHER_TOKEN_ID, now).unwrap();
    assert_eq!(
        second.override_reason.as_deref(),
        Some(CHANGE_OVERRIDE_REASON)
    );
    assert_eq!(second.overrides, vec![first.id.clone()]);

    let unrelated = open_change(
        &store,
        &build_request(
            CHANGE_INTENT,
            &[HOST_A_VM_PUBLIC_ID],
            None,
            Some(CHANGE_OVERRIDE_REASON),
        ),
        CHANGE_OTHER_TOKEN_ID,
        now,
    )
    .unwrap();
    assert!(unrelated.overrides.is_empty());
}

#[test]
fn expired_change_reads_abandoned_and_does_not_block() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);
    let first = open_change(
        &store,
        &build_request(
            CHANGE_INTENT,
            &[HOST_A_DB_PUBLIC_ID],
            Some(CHANGE_SHORT_LEASE_SECONDS),
            None,
        ),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    let expired_at = build_timestamp(T_CHANGE_EXPIRED_SECONDS);

    let stored = store.get_change(&first.id, expired_at).unwrap();
    assert_eq!(stored.state, ChangeState::Abandoned);
    assert_eq!(stored.closed_at, None);
    assert!(store.list_open_changes(expired_at).unwrap().is_empty());

    let later = open_change(
        &store,
        &build_request(CHANGE_INTENT_OTHER, &[HOST_A_WEB_PUBLIC_ID], None, None),
        CHANGE_OTHER_TOKEN_ID,
        expired_at,
    )
    .unwrap();
    assert_eq!(later.state, ChangeState::Open);
}

#[test]
fn renew_change_reuses_stored_lease_and_accepts_new_lease() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);
    let change = open_change(
        &store,
        &build_request(
            CHANGE_INTENT,
            &[HOST_A_DB_PUBLIC_ID],
            Some(CHANGE_CUSTOM_LEASE_SECONDS),
            None,
        ),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    let renew_time = build_timestamp(T_ONE_SECOND_LATER_SECONDS);

    let renewed = store
        .renew_change(&change.id, CHANGE_OWNER_TOKEN_ID, false, None, renew_time)
        .unwrap();
    assert_eq!(renewed.lease_seconds, CHANGE_CUSTOM_LEASE_SECONDS);
    assert_eq!(
        renewed.expires_at,
        build_timestamp(T_ONE_SECOND_LATER_SECONDS + i64::from(CHANGE_CUSTOM_LEASE_SECONDS))
    );
    assert_eq!(renewed.opened_at, now);
    assert_eq!(renewed.state, ChangeState::Open);

    let renewed_with_new_lease = store
        .renew_change(
            &change.id,
            CHANGE_OWNER_TOKEN_ID,
            false,
            Some(CHANGE_RENEWED_LEASE_SECONDS),
            renew_time,
        )
        .unwrap();
    assert_eq!(
        renewed_with_new_lease.lease_seconds,
        CHANGE_RENEWED_LEASE_SECONDS
    );
    assert_eq!(
        renewed_with_new_lease.expires_at,
        build_timestamp(T_ONE_SECOND_LATER_SECONDS + i64::from(CHANGE_RENEWED_LEASE_SECONDS))
    );
}

#[test]
fn change_operations_reject_non_open_and_non_owner() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);
    let change = open_change(
        &store,
        &build_request(CHANGE_INTENT, &[HOST_A_DB_PUBLIC_ID], None, None),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();

    let forbidden = store
        .renew_change(&change.id, CHANGE_OTHER_TOKEN_ID, false, None, now)
        .unwrap_err();
    assert_eq!(
        unwrap_change_error(forbidden),
        ChangeError::Forbidden {
            id: change.id.clone(),
        }
    );
    let forbidden = store
        .close_change(&change.id, CHANGE_OTHER_TOKEN_ID, false, now)
        .unwrap_err();
    assert!(matches!(
        forbidden,
        StoreError::Change(ChangeError::Forbidden { .. })
    ));
    let forbidden = store
        .abandon_change(&change.id, CHANGE_OTHER_TOKEN_ID, false, now)
        .unwrap_err();
    assert!(matches!(
        forbidden,
        StoreError::Change(ChangeError::Forbidden { .. })
    ));

    let closed = store
        .close_change(&change.id, CHANGE_OWNER_TOKEN_ID, false, now)
        .unwrap();
    assert_eq!(closed.state, ChangeState::Closed);
    assert_eq!(closed.closed_at, Some(now));

    let non_owner_closed = store
        .close_change(&change.id, CHANGE_OTHER_TOKEN_ID, false, now)
        .unwrap_err();
    assert_eq!(
        unwrap_change_error(non_owner_closed),
        ChangeError::Forbidden {
            id: change.id.clone(),
        }
    );

    for error in [
        store
            .renew_change(&change.id, CHANGE_OWNER_TOKEN_ID, false, None, now)
            .unwrap_err(),
        store
            .close_change(&change.id, CHANGE_OWNER_TOKEN_ID, false, now)
            .unwrap_err(),
        store
            .abandon_change(&change.id, CHANGE_OWNER_TOKEN_ID, false, now)
            .unwrap_err(),
    ] {
        assert!(matches!(
            error,
            StoreError::Change(ChangeError::NotOpen { .. })
        ));
    }

    let second = open_change(
        &store,
        &build_request(CHANGE_INTENT_OTHER, &[HOST_A_VM_PUBLIC_ID], None, None),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    let abandoned = store
        .abandon_change(&second.id, CHANGE_OTHER_TOKEN_ID, true, now)
        .unwrap();
    assert_eq!(abandoned.state, ChangeState::Abandoned);
    assert_eq!(abandoned.closed_at, Some(now));

    let unknown = store.get_change("missing-change", now).unwrap_err();
    assert!(matches!(
        unknown,
        StoreError::Change(ChangeError::NotFound { .. })
    ));
}

#[test]
fn expired_change_rejects_renew_close_and_abandon() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);
    let change = open_change(
        &store,
        &build_request(
            CHANGE_INTENT,
            &[HOST_A_DB_PUBLIC_ID],
            Some(CHANGE_SHORT_LEASE_SECONDS),
            None,
        ),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    let expired_at = build_timestamp(T_CHANGE_EXPIRED_SECONDS);

    for error in [
        store
            .renew_change(&change.id, CHANGE_OWNER_TOKEN_ID, false, None, expired_at)
            .unwrap_err(),
        store
            .close_change(&change.id, CHANGE_OWNER_TOKEN_ID, false, expired_at)
            .unwrap_err(),
        store
            .abandon_change(&change.id, CHANGE_OWNER_TOKEN_ID, false, expired_at)
            .unwrap_err(),
    ] {
        assert!(matches!(
            error,
            StoreError::Change(ChangeError::NotOpen { .. })
        ));
    }
}

#[test]
fn change_leases_reject_zero_and_values_above_the_maximum() {
    let config = Config {
        change_lease_seconds: CHANGE_SHORT_LEASE_SECONDS,
        max_change_lease_seconds: CHANGE_CUSTOM_LEASE_SECONDS,
        ..Config::default()
    };
    let store = Store::open_in_memory_with_config(config).unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);

    for invalid_lease in [0, CHANGE_CUSTOM_LEASE_SECONDS + 1] {
        let error = open_change(
            &store,
            &build_request(
                CHANGE_INTENT,
                &[HOST_A_DB_PUBLIC_ID],
                Some(invalid_lease),
                None,
            ),
            CHANGE_OWNER_TOKEN_ID,
            now,
        )
        .unwrap_err();
        assert!(matches!(
            error,
            StoreError::Change(ChangeError::InvalidLease { .. })
        ));
    }

    let default_lease = open_change(
        &store,
        &build_request(CHANGE_INTENT, &[HOST_A_VM_PUBLIC_ID], None, None),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    assert_eq!(default_lease.lease_seconds, CHANGE_SHORT_LEASE_SECONDS);

    let change = open_change(
        &store,
        &build_request(
            CHANGE_INTENT,
            &[HOST_A_DB_PUBLIC_ID],
            Some(CHANGE_CUSTOM_LEASE_SECONDS),
            None,
        ),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    assert_eq!(change.lease_seconds, CHANGE_CUSTOM_LEASE_SECONDS);
    for invalid_lease in [0, CHANGE_CUSTOM_LEASE_SECONDS + 1] {
        let error = store
            .renew_change(
                &change.id,
                CHANGE_OWNER_TOKEN_ID,
                false,
                Some(invalid_lease),
                now,
            )
            .unwrap_err();
        assert!(matches!(
            error,
            StoreError::Change(ChangeError::InvalidLease { .. })
        ));
    }
}

#[test]
fn changes_persist_across_store_restart() {
    let (_directory, database) = create_temp_database();
    let now = build_timestamp(T0_SECONDS);
    let (first, second) = {
        let store = Store::open(&database).unwrap();
        seed_store_with_host(&store, now);
        let first = open_change(
            &store,
            &build_request(CHANGE_INTENT, &[HOST_A_DB_PUBLIC_ID], None, None),
            CHANGE_OWNER_TOKEN_ID,
            now,
        )
        .unwrap();
        let second = open_change(
            &store,
            &build_request(
                CHANGE_INTENT_OTHER,
                &[HOST_A_WEB_PUBLIC_ID],
                Some(CHANGE_CUSTOM_LEASE_SECONDS),
                Some(CHANGE_OVERRIDE_REASON),
            ),
            CHANGE_OTHER_TOKEN_ID,
            now,
        )
        .unwrap();
        (first, second)
    };

    let reopened = Store::open(&database).unwrap();
    assert_eq!(reopened.get_change(&first.id, now).unwrap(), first);
    assert_eq!(reopened.get_change(&second.id, now).unwrap(), second);
    assert_eq!(reopened.list_open_changes(now).unwrap().len(), 2);
}

#[test]
fn vanished_node_touch_is_not_found_by_public_and_internal_id() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let reporter = seed_store_with_host(&store, now);
    let internal_id = build_node_id(&reporter, Some(HOST_A_DB_KEY)).0;
    let opened = open_change(
        &store,
        &build_request(CHANGE_INTENT, &[HOST_A_DB_PUBLIC_ID], None, None),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();

    store
        .put_report(&reporter, &build_host_report(true), now)
        .unwrap();

    let stored = store.get_change(&opened.id, now).unwrap();
    assert_eq!(stored.touches, opened.touches);
    for touch in [HOST_A_DB_PUBLIC_ID, internal_id.as_str()] {
        let error = open_change(
            &store,
            &build_request(CHANGE_INTENT_OTHER, &[touch], None, None),
            CHANGE_OTHER_TOKEN_ID,
            now,
        )
        .unwrap_err();
        assert!(
            matches!(error, StoreError::Change(ChangeError::TouchNotFound { .. })),
            "{touch}"
        );
    }

    let untouched = open_change(
        &store,
        &build_request(CHANGE_INTENT_OTHER, &[HOST_A_VM_PUBLIC_ID], None, None),
        CHANGE_OTHER_TOKEN_ID,
        now,
    )
    .unwrap();
    assert_eq!(untouched.state, ChangeState::Open);

    let missing = open_change(
        &store,
        &build_request(CHANGE_INTENT_OTHER, &[MISSING_TOUCH], None, None),
        CHANGE_OTHER_TOKEN_ID,
        now,
    )
    .unwrap_err();
    assert!(matches!(
        missing,
        StoreError::Change(ChangeError::TouchNotFound { .. })
    ));
}

#[test]
fn ambiguous_touch_lists_sorted_candidates() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let first_reporter = ReporterId(HOST_A.to_owned());
    let second_reporter = ReporterId(HOST_B.to_owned());
    for reporter in [&second_reporter, &first_reporter] {
        let mut report = build_host_report(false);
        report.subject.name = DUPLICATE_NAME.to_owned();
        store.put_report(reporter, &report, now).unwrap();
    }

    let error = open_change(
        &store,
        &build_request(CHANGE_INTENT, &[DUPLICATE_NAME], None, None),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap_err();
    let expected = vec![first_reporter.0.clone(), second_reporter.0.clone()];
    assert_eq!(
        unwrap_change_error(error),
        ChangeError::TouchAmbiguous {
            touch: DUPLICATE_NAME.to_owned(),
            candidates: expected,
        }
    );
}

#[test]
fn config_defaults_and_validation() {
    let config = Config::default();
    assert_eq!(config.change_lease_seconds, DEFAULT_CHANGE_LEASE_SECONDS);
    assert_eq!(
        config.max_change_lease_seconds,
        DEFAULT_MAX_CHANGE_LEASE_SECONDS
    );

    let zero_lease = Config {
        change_lease_seconds: 0,
        ..Config::default()
    };
    assert_eq!(zero_lease.validate(), Err(InvalidConfig::ZeroChangeLease));
    let small_maximum = Config {
        max_change_lease_seconds: DEFAULT_CHANGE_LEASE_SECONDS - 1,
        ..Config::default()
    };
    assert_eq!(
        small_maximum.validate(),
        Err(InvalidConfig::ChangeLeaseAboveMaximum)
    );
    assert_eq!(Config::default().validate(), Ok(()));
}

#[test]
fn migrates_version_3_database_to_latest_schema_preserving_data() {
    let (_directory, database) = create_temp_database();
    let connection = rusqlite::Connection::open(&database).unwrap();
    connection.execute_batch(MIGRATIONS_SQL).unwrap();
    connection.execute_batch(TOKENS_MIGRATION_SQL).unwrap();
    connection
        .execute_batch(IDENTITY_LINK_NAMES_MIGRATION_SQL)
        .unwrap();
    connection
        .pragma_update(
            None,
            PRAGMA_USER_VERSION,
            IDENTITY_LINK_NAMES_SCHEMA_VERSION,
        )
        .unwrap();
    connection
        .execute(INSERT_META_VALUE_SQL, [META_KEY, META_VALUE])
        .unwrap();
    drop(connection);

    let store = Store::open(&database).unwrap();
    drop(store);

    let connection = rusqlite::Connection::open(&database).unwrap();
    let version: i32 = connection
        .query_row(PRAGMA_USER_VERSION_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    for table in TABLES {
        let count: i32 = connection
            .query_row(TABLE_EXISTS_SQL, [table], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1, "missing table {table}");
    }
    let value: String = connection
        .query_row(SELECT_META_VALUE_SQL, [META_KEY], |row| row.get(0))
        .unwrap();
    assert_eq!(value, META_VALUE);
}

fn count_open_query_rows(connection: &rusqlite::Connection, sql: &str, now: Timestamp) -> usize {
    let now_unix_nanoseconds = now.0.unix_timestamp_nanos() as i64;
    let mut statement = connection
        .prepare(sql)
        .expect("prepare open query statement");
    let mut rows = statement
        .query(rusqlite::params![now_unix_nanoseconds])
        .expect("run open query");
    let mut count = 0;
    while rows.next().expect("read open query row").is_some() {
        count += 1;
    }
    count
}

#[test]
fn migrates_version_4_database_backfills_fractional_change_expiry() {
    let (_directory, database) = create_temp_database();
    let connection = rusqlite::Connection::open(&database).unwrap();
    connection.execute_batch(MIGRATIONS_SQL).unwrap();
    connection.execute_batch(TOKENS_MIGRATION_SQL).unwrap();
    connection
        .execute_batch(IDENTITY_LINK_NAMES_MIGRATION_SQL)
        .unwrap();
    connection.execute_batch(CHANGES_MIGRATION_SQL).unwrap();
    connection
        .pragma_update(None, PRAGMA_USER_VERSION, CHANGES_SCHEMA_VERSION)
        .unwrap();
    connection
        .execute(
            INSERT_VERSION_4_CHANGE_SQL,
            rusqlite::params![
                MIGRATION_CHANGE_ID,
                CHANGE_INTENT,
                CHANGE_ACTOR,
                CHANGE_OWNER_TOKEN_ID,
                MIGRATION_CHANGE_OPENED_AT,
                CHANGE_FRACTIONAL_EXPIRES_AT,
                i64::from(CHANGE_FRACTIONAL_LEASE_SECONDS),
            ],
        )
        .unwrap();
    drop(connection);

    let store = Store::open(&database).unwrap();
    drop(store);

    let connection = rusqlite::Connection::open(&database).unwrap();
    let version: i32 = connection
        .query_row(PRAGMA_USER_VERSION_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    let expires_at_nanoseconds: Option<i64> = connection
        .query_row(
            SELECT_CHANGE_EXPIRY_NANOSECONDS_SQL,
            [MIGRATION_CHANGE_ID],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        expires_at_nanoseconds,
        Some(CHANGE_FRACTIONAL_EXPIRES_AT_NANOSECONDS)
    );
}

#[test]
fn reopening_migrated_database_does_not_backfill_change_expiry() {
    let (_directory, database) = create_temp_database();
    let change = {
        let store = Store::open(&database).unwrap();
        let now = build_timestamp(T0_SECONDS);
        seed_store_with_host(&store, now);
        open_change(
            &store,
            &build_request(CHANGE_INTENT, &[HOST_A_DB_PUBLIC_ID], None, None),
            CHANGE_OWNER_TOKEN_ID,
            now,
        )
        .unwrap()
    };
    let connection = rusqlite::Connection::open(&database).unwrap();
    connection
        .execute(
            UPDATE_CHANGE_EXPIRY_NANOSECONDS_SQL,
            rusqlite::params![change.id, Option::<i64>::None],
        )
        .unwrap();
    drop(connection);

    let store = Store::open(&database).unwrap();
    drop(store);

    let connection = rusqlite::Connection::open(&database).unwrap();
    let expires_at_nanoseconds: Option<i64> = connection
        .query_row(SELECT_CHANGE_EXPIRY_NANOSECONDS_SQL, [change.id], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(expires_at_nanoseconds, None);
}

#[test]
fn list_open_changes_includes_clamped_far_future_expiry() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T_CLAMPED_SECONDS);
    seed_store_with_host(&store, now);
    let change = open_change(
        &store,
        &build_request(
            CHANGE_INTENT,
            &[HOST_A_DB_PUBLIC_ID],
            Some(CHANGE_SHORT_LEASE_SECONDS),
            None,
        ),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    let open_changes = store.list_open_changes(now).unwrap();
    assert_eq!(open_changes, vec![change]);
}

#[test]
fn list_open_changes_bounds_expiry_at_microsecond_boundary() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    seed_store_with_host(&store, now);
    open_change(
        &store,
        &build_request(
            CHANGE_INTENT,
            &[HOST_A_DB_PUBLIC_ID],
            Some(CHANGE_SHORT_LEASE_SECONDS),
            None,
        ),
        CHANGE_OWNER_TOKEN_ID,
        now,
    )
    .unwrap();
    let expires_at = build_timestamp(T_CHANGE_EXPIRED_SECONDS);
    let before_expiry =
        Timestamp(expires_at.0 - time::Duration::microseconds(EXPIRY_BOUNDARY_BEFORE_MICROSECONDS));
    assert_eq!(store.list_open_changes(before_expiry).unwrap().len(), 1);
    assert!(store.list_open_changes(expires_at).unwrap().is_empty());
}

#[test]
fn open_change_queries_exclude_expired_rows() {
    let (_directory, database) = create_temp_database();
    {
        let store = Store::open(&database).unwrap();
        let now = build_timestamp(T0_SECONDS);
        seed_store_with_host(&store, now);
        open_change(
            &store,
            &build_request(
                CHANGE_INTENT,
                &[HOST_A_DB_PUBLIC_ID],
                Some(CHANGE_SHORT_LEASE_SECONDS),
                None,
            ),
            CHANGE_OWNER_TOKEN_ID,
            now,
        )
        .unwrap();
        open_change(
            &store,
            &build_request(
                CHANGE_INTENT_OTHER,
                &[HOST_A_WEB_PUBLIC_ID],
                Some(CHANGE_SHORT_LEASE_SECONDS),
                Some(CHANGE_OVERRIDE_REASON),
            ),
            CHANGE_OTHER_TOKEN_ID,
            now,
        )
        .unwrap();
    }

    let connection = rusqlite::Connection::open(&database).unwrap();
    let expires_at = build_timestamp(T_CHANGE_EXPIRED_SECONDS);
    let before_expiry =
        Timestamp(expires_at.0 - time::Duration::microseconds(EXPIRY_BOUNDARY_BEFORE_MICROSECONDS));
    let after_expiry =
        Timestamp(expires_at.0 + time::Duration::microseconds(EXPIRY_BOUNDARY_AFTER_MICROSECONDS));
    for (sql, expected_open) in [
        (SELECT_OPEN_CHANGES_SQL, 2),
        (SELECT_OPEN_CHANGE_NODES_SQL, 2),
        (SELECT_OPEN_CHANGE_OVERRIDES_SQL, 1),
    ] {
        assert_eq!(
            count_open_query_rows(&connection, sql, before_expiry),
            expected_open,
            "{sql}"
        );
        // `>=` conservatively keeps the exact-boundary row; Rust derives it
        // closed, and SQL drops rows strictly past expiry.
        assert_eq!(
            count_open_query_rows(&connection, sql, expires_at),
            expected_open,
            "{sql}"
        );
        assert_eq!(
            count_open_query_rows(&connection, sql, after_expiry),
            0,
            "{sql}"
        );
    }
}

#[test]
fn change_revision_is_deterministic_order_independent_and_sensitive() {
    let first = build_revision_change("change-a", ChangeState::Open);
    let second = build_revision_change("change-b", ChangeState::Open);
    let forward = compute_change_revision(&[first.clone(), second.clone()]);
    let reverse = compute_change_revision(&[second.clone(), first.clone()]);
    assert_eq!(forward, reverse);
    assert_eq!(forward.len(), otti_api::constant::SHA256_HEX_LENGTH);
    assert!(
        forward
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    );

    let changed = compute_change_revision(std::slice::from_ref(&first));
    assert_ne!(forward, changed);
    let mut closed = first;
    closed.state = ChangeState::Closed;
    assert_ne!(changed, compute_change_revision(&[closed]));
}

//! Token storage, authentication, join exchange and migration 0002.

mod common;

use common::constant::*;
use otti_api::constant::{
    SHA256_HEX_LENGTH, TOKEN_FIELD_SEPARATOR, TOKEN_ID_HEX_LENGTH, TOKEN_PREFIX,
    TOKEN_SECRET_HEX_LENGTH,
};
use otti_api::{ReporterId, Timestamp, TokenScope};
use otti_core::constant::{
    INITIAL_SCHEMA_VERSION, INSERT_META_VALUE_SQL, META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID,
    MIGRATIONS_SQL, PRAGMA_USER_VERSION, SCHEMA_VERSION, SELECT_META_VALUE_SQL,
};
use otti_core::store::{
    AuthenticatedToken, InvalidTokenRequest, NewToken, Store, StoreError, TokenRejection,
};
use otti_core::token::{hash_token_secret, parse_presented_token};
use rusqlite::Connection;
use time::Duration;

fn build_timestamp(seconds: i64) -> Timestamp {
    Timestamp(time::OffsetDateTime::UNIX_EPOCH + Duration::seconds(seconds))
}

fn build_reporter_id(name: &str) -> ReporterId {
    ReporterId(name.to_owned())
}

fn build_token(
    scope: TokenScope,
    reporter_id: Option<ReporterId>,
    expires_at: Option<Timestamp>,
) -> NewToken {
    NewToken {
        scope,
        reporter_id,
        expires_at,
    }
}

#[test]
fn token_format_and_hash_round_trip() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let created = store
        .create_token(&build_token(TokenScope::Read, None, None), now)
        .unwrap();

    assert!(created.token.starts_with(TOKEN_PREFIX));
    let parsed = parse_presented_token(&created.token).unwrap();
    assert_eq!(parsed.id, created.summary.id);
    assert_eq!(parsed.id.len(), TOKEN_ID_HEX_LENGTH);
    assert_eq!(parsed.secret.len(), TOKEN_SECRET_HEX_LENGTH);
    assert!(
        parsed
            .id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    );
    assert!(
        parsed
            .secret
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    );
    assert_eq!(
        created.token,
        format!(
            "{TOKEN_PREFIX}{}{TOKEN_FIELD_SEPARATOR}{}",
            parsed.id, parsed.secret
        )
    );
    assert_eq!(created.summary.created_at, now);
    assert_eq!(created.summary.expires_at, None);
    assert_eq!(created.summary.consumed_at, None);
    assert_eq!(created.summary.revoked_at, None);

    let authentication = store.authenticate_token(&created.token, now).unwrap();
    assert_eq!(
        authentication,
        AuthenticatedToken {
            id: created.summary.id.clone(),
            scope: TokenScope::Read,
            reporter_id: None,
        }
    );

    assert_eq!(
        parse_presented_token(MALFORMED_TOKEN),
        Err(TokenRejection::Malformed)
    );
}

#[test]
fn stores_only_the_secret_hash() {
    let directory = tempfile::tempdir().unwrap();
    let database = directory.path().join(DB_FILE_NAME);
    let store = Store::open(&database).unwrap();
    let now = build_timestamp(T0_SECONDS);
    let created = store
        .create_token(&build_token(TokenScope::Admin, None, None), now)
        .unwrap();
    let parsed = parse_presented_token(&created.token).unwrap();

    let connection = Connection::open(&database).unwrap();
    let stored_hash: String = connection
        .query_row(SELECT_TOKEN_SECRET_HASH_SQL, [parsed.id.as_str()], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(stored_hash.len(), SHA256_HEX_LENGTH);
    assert_eq!(stored_hash, hash_token_secret(&parsed.secret));
    assert_ne!(stored_hash, parsed.secret);
}

#[test]
fn authentication_rejects_unknown_wrong_secret_and_malformed_tokens() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let created = store
        .create_token(&build_token(TokenScope::Read, None, None), now)
        .unwrap();
    let parsed = parse_presented_token(&created.token).unwrap();

    let wrong_secret = format!(
        "{TOKEN_PREFIX}{}{TOKEN_FIELD_SEPARATOR}{WRONG_TOKEN_SECRET}",
        parsed.id
    );
    assert!(matches!(
        store.authenticate_token(&wrong_secret, now),
        Err(StoreError::TokenRejected(TokenRejection::InvalidSecret))
    ));
    let unknown = format!(
        "{TOKEN_PREFIX}{UNKNOWN_TOKEN_ID}{TOKEN_FIELD_SEPARATOR}{}",
        parsed.secret
    );
    assert!(matches!(
        store.authenticate_token(&unknown, now),
        Err(StoreError::TokenRejected(TokenRejection::Unknown))
    ));
    assert!(matches!(
        store.authenticate_token(MALFORMED_TOKEN, now),
        Err(StoreError::TokenRejected(TokenRejection::Malformed))
    ));
}

#[test]
fn revoke_token_keeps_first_time_and_unknown_token_fails() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let created = store
        .create_token(&build_token(TokenScope::Read, None, None), now)
        .unwrap();

    store.revoke_token(&created.summary.id, now).unwrap();
    let later = build_timestamp(T_LATER_SECONDS);
    store.revoke_token(&created.summary.id, later).unwrap();
    let listed = store.list_tokens().unwrap();
    assert_eq!(listed[0].revoked_at, Some(now));

    assert!(matches!(
        store.authenticate_token(&created.token, later),
        Err(StoreError::TokenRejected(TokenRejection::Revoked))
    ));
    assert!(matches!(
        store.revoke_token(UNKNOWN_TOKEN_ID, now),
        Err(StoreError::UnknownToken { id }) if id == UNKNOWN_TOKEN_ID
    ));
}

#[test]
fn list_tokens_returns_metadata_without_secrets() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let read = store
        .create_token(&build_token(TokenScope::Read, None, None), now)
        .unwrap();
    let collect = store
        .create_token(
            &build_token(TokenScope::Collect, Some(build_reporter_id(HOST_A)), None),
            build_timestamp(T_ONE_SECOND_LATER_SECONDS),
        )
        .unwrap();

    let listed = store.list_tokens().unwrap();
    let serialized = serde_json::to_string(&listed).unwrap();
    assert!(!serialized.contains(&read.token));
    assert!(!serialized.contains(&collect.token));
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].id, read.summary.id);
    assert_eq!(listed[0].scope, TokenScope::Read);
    assert_eq!(listed[1].id, collect.summary.id);
    assert_eq!(listed[1].scope, TokenScope::Collect);
    assert_eq!(listed[1].reporter_id, Some(build_reporter_id(HOST_A)));
}

#[test]
fn create_token_validates_reporter_binding() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    assert!(matches!(
        store.create_token(&build_token(TokenScope::Collect, None, None), now),
        Err(StoreError::InvalidTokenRequest(
            InvalidTokenRequest::CollectRequiresReporter
        ))
    ));
    assert!(matches!(
        store.create_token(
            &build_token(TokenScope::Read, Some(build_reporter_id(HOST_A)), None),
            now
        ),
        Err(StoreError::InvalidTokenRequest(
            InvalidTokenRequest::UnexpectedReporter
        ))
    ));
}

#[test]
fn join_exchange_is_single_use_and_binds_reporter() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let join = store
        .create_token(
            &build_token(
                TokenScope::Join,
                None,
                Some(build_timestamp(T_JOIN_TOKEN_EXPIRY_SECONDS)),
            ),
            now,
        )
        .unwrap();
    let reporter = build_reporter_id(HOST_A);

    let collect = store
        .exchange_join_token(&join.summary.id, &reporter, now)
        .unwrap();
    let authentication = store.authenticate_token(&collect.token, now).unwrap();
    assert_eq!(authentication.scope, TokenScope::Collect);
    assert_eq!(authentication.reporter_id, Some(reporter.clone()));

    assert!(matches!(
        store.exchange_join_token(&join.summary.id, &reporter, now),
        Err(StoreError::TokenRejected(TokenRejection::Consumed))
    ));
    assert!(matches!(
        store.authenticate_token(&join.token, now),
        Err(StoreError::TokenRejected(TokenRejection::Consumed))
    ));
}

#[test]
fn expired_join_token_is_rejected() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let join = store
        .create_token(
            &build_token(
                TokenScope::Join,
                None,
                Some(build_timestamp(T_JOIN_TOKEN_EXPIRY_SECONDS)),
            ),
            now,
        )
        .unwrap();
    let after_expiry = build_timestamp(T_LATER_SECONDS);
    assert!(matches!(
        store.exchange_join_token(&join.summary.id, &build_reporter_id(HOST_A), after_expiry),
        Err(StoreError::TokenRejected(TokenRejection::Expired))
    ));
    assert!(matches!(
        store.authenticate_token(&join.token, after_expiry),
        Err(StoreError::TokenRejected(TokenRejection::Expired))
    ));
}

#[test]
fn rejoin_revokes_previous_collect_token_for_same_reporter() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let reporter = build_reporter_id(HOST_A);
    let other_reporter = build_reporter_id(VM_A1);
    let first_join = store
        .create_token(
            &build_token(
                TokenScope::Join,
                None,
                Some(build_timestamp(T_JOIN_TOKEN_EXPIRY_SECONDS)),
            ),
            now,
        )
        .unwrap();
    let second_join = store
        .create_token(
            &build_token(
                TokenScope::Join,
                None,
                Some(build_timestamp(T_JOIN_TOKEN_EXPIRY_SECONDS)),
            ),
            now,
        )
        .unwrap();
    let other_join = store
        .create_token(
            &build_token(
                TokenScope::Join,
                None,
                Some(build_timestamp(T_JOIN_TOKEN_EXPIRY_SECONDS)),
            ),
            now,
        )
        .unwrap();

    let first = store
        .exchange_join_token(&first_join.summary.id, &reporter, now)
        .unwrap();
    let other = store
        .exchange_join_token(&other_join.summary.id, &other_reporter, now)
        .unwrap();
    let second = store
        .exchange_join_token(&second_join.summary.id, &reporter, now)
        .unwrap();

    assert!(matches!(
        store.authenticate_token(&first.token, now),
        Err(StoreError::TokenRejected(TokenRejection::Revoked))
    ));
    assert_eq!(
        store
            .authenticate_token(&second.token, now)
            .unwrap()
            .reporter_id,
        Some(reporter)
    );
    assert_eq!(
        store
            .authenticate_token(&other.token, now)
            .unwrap()
            .reporter_id,
        Some(other_reporter)
    );
}

#[test]
fn bootstrap_admin_token_is_created_once_and_recorded_in_meta() {
    let directory = tempfile::tempdir().unwrap();
    let database = directory.path().join(DB_FILE_NAME);
    let store = Store::open(&database).unwrap();
    let now = build_timestamp(T0_SECONDS);

    let created = store
        .ensure_bootstrap_admin_token(now)
        .unwrap()
        .expect("first bootstrap creates a token");
    assert_eq!(created.summary.scope, TokenScope::Admin);
    assert!(store.ensure_bootstrap_admin_token(now).unwrap().is_none());
    assert_eq!(store.list_tokens().unwrap().len(), 1);
    let authentication = store.authenticate_token(&created.token, now).unwrap();
    assert_eq!(authentication.scope, TokenScope::Admin);

    let connection = Connection::open(&database).unwrap();
    let recorded: String = connection
        .query_row(
            SELECT_META_VALUE_SQL,
            [META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(recorded, created.summary.id);
}

#[test]
fn migrates_from_version_1_database_to_tokens_schema() {
    let directory = tempfile::tempdir().unwrap();
    let database = directory.path().join(DB_FILE_NAME);
    let connection = Connection::open(&database).unwrap();
    connection.execute_batch(MIGRATIONS_SQL).unwrap();
    connection
        .pragma_update(None, PRAGMA_USER_VERSION, INITIAL_SCHEMA_VERSION)
        .unwrap();
    connection
        .execute(INSERT_META_VALUE_SQL, [META_KEY, META_VALUE])
        .unwrap();
    drop(connection);

    let store = Store::open(&database).unwrap();
    assert!(store.list_tokens().unwrap().is_empty());

    let connection = Connection::open(&database).unwrap();
    let version: i32 = connection
        .query_row(PRAGMA_USER_VERSION_SQL, [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    let tokens_table_count: i32 = connection
        .query_row(TABLE_EXISTS_SQL, ["tokens"], |row| row.get(0))
        .unwrap();
    assert_eq!(tokens_table_count, 1);
    let meta_value: String = connection
        .query_row(SELECT_META_VALUE_SQL, [META_KEY], |row| row.get(0))
        .unwrap();
    assert_eq!(meta_value, META_VALUE);
}

#[test]
fn refuses_revoking_last_admin_token() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let first = store
        .create_token(&build_token(TokenScope::Admin, None, None), now)
        .unwrap();
    assert!(matches!(
        store.revoke_token(&first.summary.id, now),
        Err(StoreError::LastAdminToken)
    ));
    let second = store
        .create_token(&build_token(TokenScope::Admin, None, None), now)
        .unwrap();
    store.revoke_token(&first.summary.id, now).unwrap();
    assert!(matches!(
        store.revoke_token(&second.summary.id, now),
        Err(StoreError::LastAdminToken)
    ));
}

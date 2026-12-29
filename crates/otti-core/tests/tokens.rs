//! Token storage, authentication, join exchange and migration 0002.

mod common;

use std::path::PathBuf;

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
    AuthenticatedToken, CreatedToken, InvalidTokenRequest, NewToken, Store, StoreError,
    TokenRejection,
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

fn open_database_store() -> (tempfile::TempDir, PathBuf, Store) {
    let directory = tempfile::tempdir().expect("temp dir");
    let database = directory.path().join(DB_FILE_NAME);
    let store = Store::open(&database).expect("open store");
    (directory, database, store)
}

fn create_token_at(store: &Store, scope: TokenScope, now: Timestamp) -> CreatedToken {
    store
        .create_token(&build_token(scope, None, None), now)
        .expect("create token")
}

fn create_expiring_token(
    store: &Store,
    scope: TokenScope,
    expires_at: Timestamp,
    now: Timestamp,
) -> CreatedToken {
    store
        .create_token(&build_token(scope, None, Some(expires_at)), now)
        .expect("create expiring token")
}

fn create_bootstrap_admin(store: &Store, now: Timestamp) -> CreatedToken {
    store
        .ensure_bootstrap_admin_token(now)
        .expect("create bootstrap admin")
        .expect("bootstrap admin token")
}

fn replace_token_id(token: &str, id: &str) -> String {
    let parsed = parse_presented_token(token).expect("parse token id");
    format!("{TOKEN_PREFIX}{id}{TOKEN_FIELD_SEPARATOR}{}", parsed.secret)
}

fn replace_token_secret(token: &str, secret: &str) -> String {
    let parsed = parse_presented_token(token).expect("parse token secret");
    format!("{TOKEN_PREFIX}{}{TOKEN_FIELD_SEPARATOR}{secret}", parsed.id)
}

fn assert_token_rejected(store: &Store, token: &str, now: Timestamp, expected: TokenRejection) {
    assert!(matches!(
        store.authenticate_token(token, now),
        Err(StoreError::TokenRejected(actual)) if actual == expected
    ));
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
    let (_directory, database, store) = open_database_store();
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
    let wrong_secret = replace_token_secret(&created.token, WRONG_TOKEN_SECRET);
    assert_token_rejected(&store, &wrong_secret, now, TokenRejection::InvalidSecret);
    let unknown = replace_token_id(&created.token, UNKNOWN_TOKEN_ID);
    assert_token_rejected(&store, &unknown, now, TokenRejection::Unknown);
    assert_token_rejected(&store, MALFORMED_TOKEN, now, TokenRejection::Malformed);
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

    assert_token_rejected(&store, &created.token, later, TokenRejection::Revoked);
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
    let join = create_expiring_token(
        &store,
        TokenScope::Join,
        build_timestamp(T_JOIN_TOKEN_EXPIRY_SECONDS),
        now,
    );
    let after_expiry = build_timestamp(T_LATER_SECONDS);
    assert!(matches!(
        store.exchange_join_token(&join.summary.id, &build_reporter_id(HOST_A), after_expiry),
        Err(StoreError::TokenRejected(TokenRejection::Expired))
    ));
    assert_token_rejected(&store, &join.token, after_expiry, TokenRejection::Expired);
}

#[test]
fn rejoin_revokes_previous_collect_token_for_same_reporter() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let reporter = build_reporter_id(HOST_A);
    let other_reporter = build_reporter_id(VM_A1);
    let join_expiry = build_timestamp(T_JOIN_TOKEN_EXPIRY_SECONDS);
    let first_join = create_expiring_token(&store, TokenScope::Join, join_expiry, now);
    let second_join = create_expiring_token(&store, TokenScope::Join, join_expiry, now);
    let other_join = create_expiring_token(&store, TokenScope::Join, join_expiry, now);

    let first = store
        .exchange_join_token(&first_join.summary.id, &reporter, now)
        .unwrap();
    let other = store
        .exchange_join_token(&other_join.summary.id, &other_reporter, now)
        .unwrap();
    let second = store
        .exchange_join_token(&second_join.summary.id, &reporter, now)
        .unwrap();

    assert_token_rejected(&store, &first.token, now, TokenRejection::Revoked);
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
    let (_directory, database, store) = open_database_store();
    let now = build_timestamp(T0_SECONDS);

    assert_eq!(
        store
            .get_bootstrap_admin_token_id()
            .expect("read recorded id"),
        None
    );
    let created = create_bootstrap_admin(&store, now);
    assert_eq!(created.summary.scope, TokenScope::Admin);
    assert_eq!(
        store
            .get_bootstrap_admin_token_id()
            .expect("read recorded id"),
        Some(created.summary.id.clone())
    );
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

#[test]
fn revoking_admin_token_ignores_expired_admin_tokens() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let first = create_token_at(&store, TokenScope::Admin, now);
    let second = create_expiring_token(
        &store,
        TokenScope::Admin,
        build_timestamp(T_JOIN_TOKEN_EXPIRY_SECONDS),
        now,
    );
    let after_expiry = build_timestamp(T_LATER_SECONDS);
    assert!(matches!(
        store.revoke_token(&first.summary.id, after_expiry),
        Err(StoreError::LastAdminToken)
    ));
    store
        .revoke_token(&second.summary.id, after_expiry)
        .expect("revoking an expired admin token leaves the usable one");
    assert!(store.authenticate_token(&first.token, after_expiry).is_ok());

    let third = create_token_at(&store, TokenScope::Admin, after_expiry);
    store.revoke_token(&first.summary.id, after_expiry).unwrap();
    assert_token_rejected(&store, &first.token, after_expiry, TokenRejection::Revoked);
    assert!(store.authenticate_token(&third.token, after_expiry).is_ok());
}

#[test]
fn admin_token_expiry_uses_full_timestamp_precision() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let expires_at =
        Timestamp(now.0 + Duration::microseconds(ADMIN_TOKEN_EXPIRY_OFFSET_MICROSECONDS));
    let first = create_token_at(&store, TokenScope::Admin, now);
    let second = create_expiring_token(&store, TokenScope::Admin, expires_at, now);
    store
        .revoke_token(&first.summary.id, now)
        .expect("sub-millisecond valid admin counts");
    let third = create_token_at(&store, TokenScope::Admin, expires_at);
    store
        .revoke_token(&second.summary.id, expires_at)
        .expect("admin expired at boundary is revocable");
    assert!(store.authenticate_token(&third.token, expires_at).is_ok());
    assert!(matches!(
        store.revoke_token(&third.summary.id, expires_at),
        Err(StoreError::LastAdminToken)
    ));
}

#[test]
fn admin_token_expiring_at_now_does_not_count_as_usable() {
    let store = Store::open_in_memory().unwrap();
    let now = build_timestamp(T0_SECONDS);
    let expiring = create_expiring_token(
        &store,
        TokenScope::Admin,
        now,
        build_timestamp(T_SERVER_BOOT_SECONDS),
    );
    let survivor = create_token_at(&store, TokenScope::Admin, now);
    assert!(matches!(
        store.revoke_token(&survivor.summary.id, now),
        Err(StoreError::LastAdminToken)
    ));
    store
        .revoke_token(&expiring.summary.id, now)
        .expect("expired admin token is revocable");
}

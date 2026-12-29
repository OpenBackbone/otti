//! Token creation, verification, revocation and bootstrap admin metadata.

use otti_api::constant::{TOKEN_FIELD_SEPARATOR, TOKEN_PREFIX};
use otti_api::{ReporterId, Timestamp, TokenScope, TokenSummary};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_rusqlite::{from_rows, to_params_named};

use crate::constant::{
    INSERT_META_VALUE_SQL, INSERT_TOKEN_SQL, MARK_JOIN_TOKEN_CONSUMED_SQL,
    META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID, REVOKE_COLLECT_TOKENS_FOR_REPORTER_SQL, REVOKE_TOKEN_SQL,
    SELECT_META_VALUE_SQL, SELECT_TOKEN_SQL, SELECT_TOKENS_SQL,
    SELECT_UNREVOKED_ADMIN_TOKEN_EXPIRIES_SQL,
};
use crate::token::{
    ParsedToken, compare_secret_hashes, generate_token_id, generate_token_secret,
    hash_token_secret, parse_presented_token,
};

use super::{
    Store, StoreError, decode_timestamp, encode_timestamp, lock_connection, select_optional_row,
    serde_deserialization_error, serde_serialization_error,
};

/// Parameters for creating a token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewToken {
    /// Scope the token grants.
    pub scope: TokenScope,
    /// Reporter a `collect` token is bound to.
    pub reporter_id: Option<ReporterId>,
    /// Server time after which the token is rejected; `None` for no expiry.
    pub expires_at: Option<Timestamp>,
}

/// A newly created token whose secret is shown once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedToken {
    /// Full token in the `otti_<id>_<secret>` format.
    pub token: String,
    /// Secret-free metadata of the token.
    pub summary: TokenSummary,
}

/// Identity of an authenticated token, without its secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedToken {
    /// Token ID.
    pub id: String,
    /// Scope the token grants.
    pub scope: TokenScope,
    /// Reporter a `collect` token is bound to.
    pub reporter_id: Option<ReporterId>,
}

/// Why a presented token was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TokenRejection {
    /// The text does not match the `otti_<id>_<secret>` format.
    #[error("token is malformed")]
    Malformed,
    /// No token has the presented ID.
    #[error("token is unknown")]
    Unknown,
    /// The secret hash does not match the stored hash.
    #[error("token secret does not match")]
    InvalidSecret,
    /// The token has the wrong scope for the operation.
    #[error("token has the wrong scope")]
    WrongScope,
    /// The token was revoked.
    #[error("token is revoked")]
    Revoked,
    /// The token is past its expiry time.
    #[error("token is expired")]
    Expired,
    /// The token was already exchanged or otherwise consumed.
    #[error("token is consumed")]
    Consumed,
}

/// Why a token creation request is inconsistent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidTokenRequest {
    /// A `collect` token must be bound to a reporter.
    #[error("a collect token requires a reporter_id")]
    CollectRequiresReporter,
    /// Only a `collect` token may be bound to a reporter.
    #[error("only a collect token may set a reporter_id")]
    UnexpectedReporter,
}

/// A full `tokens` row including the secret hash.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct TokenRow {
    id: String,
    secret_hash: String,
    scope: TokenScope,
    reporter_id: Option<ReporterId>,
    created_at: Timestamp,
    expires_at: Option<Timestamp>,
    consumed_at: Option<Timestamp>,
    revoked_at: Option<Timestamp>,
}

/// Failure installing the bootstrap admin token; no metadata row is committed
/// on error.
#[derive(Debug)]
pub enum BootstrapAdminTokenError<PersistError> {
    /// A store operation failed.
    Store(StoreError),
    /// Persisting the created token failed; the transaction was rolled back.
    Persist(PersistError),
}

impl<PersistError> From<StoreError> for BootstrapAdminTokenError<PersistError> {
    fn from(error: StoreError) -> Self {
        BootstrapAdminTokenError::Store(error)
    }
}

impl<PersistError> From<rusqlite::Error> for BootstrapAdminTokenError<PersistError> {
    fn from(error: rusqlite::Error) -> Self {
        BootstrapAdminTokenError::Store(StoreError::from(error))
    }
}

fn build_token_summary(row: &TokenRow) -> TokenSummary {
    TokenSummary {
        id: row.id.clone(),
        scope: row.scope,
        reporter_id: row.reporter_id.clone(),
        created_at: row.created_at,
        expires_at: row.expires_at,
        consumed_at: row.consumed_at,
        revoked_at: row.revoked_at,
    }
}

fn create_token_row(
    scope: TokenScope,
    reporter_id: Option<ReporterId>,
    expires_at: Option<Timestamp>,
    now: Timestamp,
) -> Result<(TokenRow, String), StoreError> {
    let id = generate_token_id().map_err(StoreError::Random)?;
    let secret = generate_token_secret().map_err(StoreError::Random)?;
    let token = format!("{TOKEN_PREFIX}{id}{TOKEN_FIELD_SEPARATOR}{secret}");
    let row = TokenRow {
        id,
        secret_hash: hash_token_secret(&secret),
        scope,
        reporter_id,
        created_at: now,
        expires_at,
        consumed_at: None,
        revoked_at: None,
    };
    Ok((row, token))
}

fn insert_token_row(connection: &Connection, row: &TokenRow) -> Result<(), StoreError> {
    let named = to_params_named(row).map_err(serde_serialization_error)?;
    connection.execute(INSERT_TOKEN_SQL, named.to_slice().as_slice())?;
    Ok(())
}

fn select_token_row(connection: &Connection, id: &str) -> Result<Option<TokenRow>, StoreError> {
    select_optional_row::<TokenRow>(connection, SELECT_TOKEN_SQL, id)
}

fn verify_presented_secret(row: &TokenRow, parsed: &ParsedToken) -> Result<(), StoreError> {
    let presented_hash = hash_token_secret(&parsed.secret);
    let matches: bool = compare_secret_hashes(&row.secret_hash, &presented_hash).into();
    if !matches {
        return Err(TokenRejection::InvalidSecret.into());
    }
    Ok(())
}

fn validate_token_status(row: &TokenRow, now: Timestamp) -> Result<(), TokenRejection> {
    if row.revoked_at.is_some() {
        return Err(TokenRejection::Revoked);
    }
    if row.consumed_at.is_some() {
        return Err(TokenRejection::Consumed);
    }
    if row.expires_at.is_some_and(|expires_at| now >= expires_at) {
        return Err(TokenRejection::Expired);
    }
    Ok(())
}

fn load_meta_value(connection: &Connection, key: &str) -> Result<Option<String>, StoreError> {
    let value = connection
        .query_row(SELECT_META_VALUE_SQL, params![key], |row| row.get(0))
        .optional()?;
    Ok(value)
}

fn count_valid_admin_tokens(connection: &Connection, now: Timestamp) -> Result<i64, StoreError> {
    let mut statement = connection.prepare(SELECT_UNREVOKED_ADMIN_TOKEN_EXPIRIES_SQL)?;
    let rows = statement.query_map([], |row| row.get::<_, Option<String>>(0))?;
    let mut count = 0;
    for row in rows {
        let expires_at = match row? {
            Some(text) => Some(decode_timestamp(&text)?),
            None => None,
        };
        if expires_at.is_none_or(|expires_at| now < expires_at) {
            count += 1;
        }
    }
    Ok(count)
}

fn validate_new_token(new_token: &NewToken) -> Result<(), StoreError> {
    match (new_token.scope, &new_token.reporter_id) {
        (TokenScope::Collect, None) => Err(InvalidTokenRequest::CollectRequiresReporter.into()),
        (TokenScope::Collect, Some(_)) => Ok(()),
        (_, Some(_)) => Err(InvalidTokenRequest::UnexpectedReporter.into()),
        (_, None) => Ok(()),
    }
}

impl Store {
    /// Creates a token with a random ID and secret, storing only the SHA-256
    /// hash of the secret.
    pub fn create_token(
        &self,
        new_token: &NewToken,
        now: Timestamp,
    ) -> Result<CreatedToken, StoreError> {
        validate_new_token(new_token)?;
        let (row, token) = create_token_row(
            new_token.scope,
            new_token.reporter_id.clone(),
            new_token.expires_at,
            now,
        )?;
        let connection = lock_connection(&self.connection)?;
        insert_token_row(&connection, &row)?;
        Ok(CreatedToken {
            token,
            summary: build_token_summary(&row),
        })
    }

    /// Lists every token's metadata without secrets, ordered by creation time
    /// and ID.
    pub fn list_tokens(&self) -> Result<Vec<TokenSummary>, StoreError> {
        let connection = lock_connection(&self.connection)?;
        let mut statement = connection.prepare(SELECT_TOKENS_SQL)?;
        let rows = statement.query([])?;
        let mut tokens = Vec::new();
        for row in from_rows::<TokenSummary>(rows) {
            tokens.push(row.map_err(serde_deserialization_error)?);
        }
        Ok(tokens)
    }

    /// Revokes the token with `id`, keeping its first revocation time; refuses
    /// to revoke the last usable admin token.
    pub fn revoke_token(&self, id: &str, now: Timestamp) -> Result<(), StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let Some(row) = select_token_row(&transaction, id)? else {
            return Err(StoreError::UnknownToken { id: id.to_owned() });
        };
        let target_is_usable_admin = row.scope == TokenScope::Admin
            && row.revoked_at.is_none()
            && row.consumed_at.is_none()
            && !row.expires_at.is_some_and(|expires_at| now >= expires_at);
        if target_is_usable_admin && count_valid_admin_tokens(&transaction, now)? <= 1 {
            return Err(StoreError::LastAdminToken);
        }
        let revoked_at = encode_timestamp(now)?;
        transaction.execute(REVOKE_TOKEN_SQL, params![id, revoked_at])?;
        transaction.commit()?;
        Ok(())
    }

    /// Authenticates a presented token, checking its secret hash and whether
    /// it is revoked, expired or consumed.
    pub fn authenticate_token(
        &self,
        presented_token: &str,
        now: Timestamp,
    ) -> Result<AuthenticatedToken, StoreError> {
        let parsed = parse_presented_token(presented_token)?;
        let connection = lock_connection(&self.connection)?;
        // Token IDs are not secret, so an unknown ID can return before hashing.
        let Some(row) = select_token_row(&connection, &parsed.id)? else {
            return Err(TokenRejection::Unknown.into());
        };
        verify_presented_secret(&row, &parsed)?;
        validate_token_status(&row, now)?;
        Ok(AuthenticatedToken {
            id: row.id,
            scope: row.scope,
            reporter_id: row.reporter_id,
        })
    }

    /// Atomically consumes the join token `join_token_id` and creates a
    /// `collect` token bound to `reporter_id`, revoking any previous unrevoked
    /// `collect` token for that reporter.
    pub fn exchange_join_token(
        &self,
        join_token_id: &str,
        reporter_id: &ReporterId,
        now: Timestamp,
    ) -> Result<CreatedToken, StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let Some(row) = select_token_row(&transaction, join_token_id)? else {
            return Err(TokenRejection::Unknown.into());
        };
        if row.scope != TokenScope::Join {
            return Err(TokenRejection::WrongScope.into());
        }
        validate_token_status(&row, now)?;
        let now_text = encode_timestamp(now)?;
        let consumed = transaction.execute(
            MARK_JOIN_TOKEN_CONSUMED_SQL,
            params![join_token_id, now_text],
        )?;
        if consumed == 0 {
            return Err(TokenRejection::Consumed.into());
        }
        transaction.execute(
            REVOKE_COLLECT_TOKENS_FOR_REPORTER_SQL,
            params![reporter_id.0.as_str(), now_text],
        )?;
        let (new_row, token) =
            create_token_row(TokenScope::Collect, Some(reporter_id.clone()), None, now)?;
        insert_token_row(&transaction, &new_row)?;
        transaction.commit()?;
        Ok(CreatedToken {
            token,
            summary: build_token_summary(&new_row),
        })
    }

    /// Creates the bootstrap admin token once and records its ID in `meta`;
    /// returns `None` when it was already created.
    pub fn ensure_bootstrap_admin_token(
        &self,
        now: Timestamp,
    ) -> Result<Option<CreatedToken>, StoreError> {
        let persisted =
            self.ensure_bootstrap_admin_token_with(now, |_| Ok::<(), std::convert::Infallible>(()));
        match persisted {
            Ok(created) => Ok(created),
            Err(BootstrapAdminTokenError::Store(error)) => Err(error),
            Err(BootstrapAdminTokenError::Persist(never)) => match never {},
        }
    }

    /// Creates the bootstrap admin token once and runs `persist` while the
    /// transaction is still open, committing the meta row only after `persist`
    /// succeeds.
    pub fn ensure_bootstrap_admin_token_with<PersistError>(
        &self,
        now: Timestamp,
        persist: impl FnOnce(&CreatedToken) -> Result<(), PersistError>,
    ) -> Result<Option<CreatedToken>, BootstrapAdminTokenError<PersistError>> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let existing = load_meta_value(&transaction, META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID)?;
        if existing.is_some() {
            return Ok(None);
        }
        let (row, token) = create_token_row(TokenScope::Admin, None, None, now)?;
        insert_token_row(&transaction, &row)?;
        let created = CreatedToken {
            token,
            summary: build_token_summary(&row),
        };
        persist(&created).map_err(BootstrapAdminTokenError::Persist)?;
        transaction.execute(
            INSERT_META_VALUE_SQL,
            params![META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID, row.id.as_str()],
        )?;
        transaction.commit()?;
        Ok(Some(created))
    }

    /// Reads the ID of the recorded bootstrap admin token, if any.
    pub fn get_bootstrap_admin_token_id(&self) -> Result<Option<String>, StoreError> {
        let connection = lock_connection(&self.connection)?;
        load_meta_value(&connection, META_KEY_BOOTSTRAP_ADMIN_TOKEN_ID)
    }
}

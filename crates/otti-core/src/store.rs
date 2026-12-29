//! SQLite storage of the latest reports, leases and identity decisions.
//!
//! [`Store`] owns the database connection; private submodules group its
//! operations by domain while the public types stay re-exported here.

mod changes;
mod migrations;
mod reporters;
mod tokens;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use otti_api::{ReporterId, Timestamp};
use rusqlite::{Connection, params};
use serde::de::DeserializeOwned;
use serde_rusqlite::{from_row, from_rows};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use crate::change::ChangeError;
use crate::config::Config;
use crate::constant::{
    FOREIGN_KEYS_ENABLED, JOURNAL_MODE_WAL, PRAGMA_FOREIGN_KEYS, PRAGMA_JOURNAL_MODE,
    VACUUM_INTO_SQL,
};

pub use reporters::{IdentityLink, Inputs, Lease, LeaseFlag, StoredReport};
pub use tokens::{
    AuthenticatedToken, BootstrapAdminTokenError, CreatedToken, InvalidTokenRequest, NewToken,
    TokenRejection,
};

/// The store's SQLite connection behind a mutex and its core configuration.
/// One server process owns a database; concurrent requests share this lock.
pub struct Store {
    connection: Mutex<rusqlite::Connection>,
    config: Config,
}

/// Errors returned by [`Store`] operations.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// An SQLite operation failed.
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Applying schema migrations failed.
    #[error("migration error: {0}")]
    Migration(#[from] rusqlite_migration::Error),
    /// Encoding or decoding a report body failed.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    /// Formatting or parsing a stored timestamp failed.
    #[error("timestamp error: {0}")]
    Time(#[from] time::Error),
    /// `put_report` received an unsupported report format.
    #[error("unsupported report format {got} (expected {expected})")]
    UnsupportedFormat {
        /// The `format` value that was sent.
        got: u32,
        /// The only accepted format.
        expected: u32,
    },
    /// The store mutex was poisoned by a panicking thread.
    #[error("store lock poisoned")]
    Poisoned,
    /// `backup` refused to overwrite an existing file.
    #[error("backup target already exists: {0}")]
    BackupExists(PathBuf),
    /// `resolve_conflict` was given an instance that is not part of the lease.
    #[error("reporter {reporter:?} has no instance {instance_id}")]
    UnknownInstance {
        /// The reporter whose lease was inspected.
        reporter: ReporterId,
        /// The instance that did not match.
        instance_id: Uuid,
    },
    /// `put_report` received a node whose metadata is larger than the
    /// configured limit.
    #[error("metadata of node {key:?} exceeds {max_bytes} bytes")]
    MetadataTooLarge {
        /// Key of the node whose metadata is too large, as its reporter sent it.
        key: String,
        /// Largest metadata the config allows, in bytes.
        max_bytes: u32,
    },
    /// A created token request is inconsistent.
    #[error(transparent)]
    InvalidTokenRequest(#[from] InvalidTokenRequest),
    /// A presented or stored token was rejected.
    #[error(transparent)]
    TokenRejected(#[from] TokenRejection),
    /// A coordination change operation failed.
    #[error(transparent)]
    Change(#[from] ChangeError),
    /// Revoking the only usable admin token was refused.
    #[error("cannot revoke the last valid admin token")]
    LastAdminToken,
    /// No token has the requested ID.
    #[error("token {id} not found")]
    UnknownToken {
        /// The ID that matched no token.
        id: String,
    },
    /// The operating system random source failed.
    #[error("random source error: {0}")]
    Random(getrandom::Error),
}

fn encode_timestamp(timestamp: Timestamp) -> Result<String, StoreError> {
    timestamp
        .0
        .format(&Rfc3339)
        .map_err(time::Error::from)
        .map_err(StoreError::from)
}

fn decode_timestamp(text: &str) -> Result<Timestamp, StoreError> {
    OffsetDateTime::parse(text, &Rfc3339)
        .map(Timestamp)
        .map_err(time::Error::from)
        .map_err(StoreError::from)
}

/// Converts a timestamp to unix nanoseconds, clamped to the 64-bit integer
/// range.
fn encode_timestamp_nanoseconds(timestamp: Timestamp) -> i64 {
    let nanoseconds = timestamp.0.unix_timestamp_nanos();
    let clamped = nanoseconds.clamp(i128::from(i64::MIN), i128::from(i64::MAX));
    clamped as i64
}

fn serde_serialization_error(error: serde_rusqlite::Error) -> StoreError {
    StoreError::Json(<serde_json::Error as serde::ser::Error>::custom(error))
}

fn serde_deserialization_error(error: serde_rusqlite::Error) -> StoreError {
    StoreError::Json(<serde_json::Error as serde::de::Error>::custom(error))
}

fn lock_connection(
    connection: &Mutex<Connection>,
) -> Result<MutexGuard<'_, Connection>, StoreError> {
    let Ok(guard) = connection.lock() else {
        return Err(StoreError::Poisoned);
    };
    Ok(guard)
}

fn finish_open(mut connection: Connection, config: Config) -> Result<Store, StoreError> {
    connection.pragma_update(None, PRAGMA_FOREIGN_KEYS, FOREIGN_KEYS_ENABLED)?;
    migrations::migrations().to_latest(&mut connection)?;
    Ok(Store {
        connection: Mutex::new(connection),
        config,
    })
}

fn select_optional_row<Row: DeserializeOwned>(
    connection: &Connection,
    sql: &str,
    id: &str,
) -> Result<Option<Row>, StoreError> {
    let mut statement = connection.prepare(sql)?;
    let mut rows = statement.query(params![id])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let value = from_row::<Row>(row).map_err(serde_deserialization_error)?;
    Ok(Some(value))
}

fn load_rows<Row: DeserializeOwned>(
    connection: &Connection,
    sql: &str,
    parameters: impl rusqlite::Params,
) -> Result<Vec<Row>, StoreError> {
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query(parameters)?;
    from_rows::<Row>(rows)
        .map(|row| row.map_err(serde_deserialization_error))
        .collect()
}

impl Store {
    /// Opens or creates the database at `path` with the default core
    /// configuration, WAL, foreign keys and the latest schema.
    pub fn open(path: &Path) -> Result<Store, StoreError> {
        Store::open_with_config(path, Config::default())
    }

    /// Opens or creates the database at `path` with `config`, WAL, foreign
    /// keys and the latest schema.
    pub fn open_with_config(path: &Path, config: Config) -> Result<Store, StoreError> {
        let connection = Connection::open(path)?;
        connection.pragma_update(None, PRAGMA_JOURNAL_MODE, JOURNAL_MODE_WAL)?;
        finish_open(connection, config)
    }

    /// Opens a fresh in-memory database with the default core configuration
    /// and the latest schema, for tests.
    pub fn open_in_memory() -> Result<Store, StoreError> {
        Store::open_in_memory_with_config(Config::default())
    }

    /// Opens a fresh in-memory database with `config` and the latest schema,
    /// for tests.
    pub fn open_in_memory_with_config(config: Config) -> Result<Store, StoreError> {
        let connection = Connection::open_in_memory()?;
        finish_open(connection, config)
    }

    /// Reads every stored report, lease and identity link in one transaction.
    pub fn load(&self) -> Result<Inputs, StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction()?;
        let inputs = reporters::load_inputs(&transaction)?;
        transaction.commit()?;
        Ok(inputs)
    }

    /// Writes a consistent copy of the database to `path` without overwriting
    /// an existing file.
    pub fn backup(&self, path: &Path) -> Result<(), StoreError> {
        if path.exists() {
            return Err(StoreError::BackupExists(path.to_path_buf()));
        }
        let connection = lock_connection(&self.connection)?;
        let target = path.to_string_lossy();
        connection.execute(VACUUM_INTO_SQL, params![target.as_ref()])?;
        Ok(())
    }
}

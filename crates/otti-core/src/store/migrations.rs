//! Schema migrations and their change-expiry backfill.

use rusqlite::{Connection, Transaction, params};
use rusqlite_migration::{HookError, HookResult, M, Migrations};

use crate::constant::{
    CHANGE_EXPIRY_MIGRATION_SQL, CHANGES_MIGRATION_SQL, IDENTITY_LINK_NAMES_MIGRATION_SQL,
    MIGRATIONS_SQL, SELECT_UNMIGRATED_CHANGE_EXPIRIES_SQL, TOKENS_MIGRATION_SQL,
    UPDATE_CHANGE_EXPIRY_NANOSECONDS_SQL,
};

use super::{decode_timestamp, encode_timestamp_nanoseconds};

/// Backfills unix nanosecond change expiry values inside the change expiry
/// migration.
fn backfill_change_expiry_hook(transaction: &Transaction) -> HookResult {
    for (id, expires_at) in select_unmigrated_change_expiries(transaction)? {
        backfill_change_expiry_row(transaction, &id, &expires_at)?;
    }
    Ok(())
}

/// Reads the ID and text expiry of changes that still need a nanosecond expiry.
fn select_unmigrated_change_expiries(
    connection: &Connection,
) -> Result<Vec<(String, String)>, HookError> {
    let mut statement = connection.prepare(SELECT_UNMIGRATED_CHANGE_EXPIRIES_SQL)?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut pending = Vec::new();
    for row in rows {
        pending.push(row?);
    }
    Ok(pending)
}

/// Backfills one change's unix nanosecond expiry from its stored text.
fn backfill_change_expiry_row(connection: &Connection, id: &str, expires_at: &str) -> HookResult {
    let expires_at = decode_timestamp(expires_at)
        .map_err(|error| HookError::Hook(format!("change {id}: {error}")))?;
    let nanoseconds = encode_timestamp_nanoseconds(expires_at);
    connection.execute(
        UPDATE_CHANGE_EXPIRY_NANOSECONDS_SQL,
        params![id, nanoseconds],
    )?;
    Ok(())
}

/// The ordered schema migrations embedded in the binary.
pub(super) fn migrations() -> Migrations<'static> {
    Migrations::new(vec![
        M::up(MIGRATIONS_SQL),
        M::up(TOKENS_MIGRATION_SQL),
        M::up(IDENTITY_LINK_NAMES_MIGRATION_SQL),
        M::up(CHANGES_MIGRATION_SQL),
        M::up_with_hook(CHANGE_EXPIRY_MIGRATION_SQL, backfill_change_expiry_hook),
    ])
}

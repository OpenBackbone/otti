//! Coordination changes: opening, renewing, closing and reading change leases.

use otti_api::{
    Change, ChangeOpenRequest, ChangeOpenResponse, ChangeState, ChangeTouch, NodeId, Timestamp,
};
use rusqlite::{Connection, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_rusqlite::to_params_named;
use uuid::Uuid;

use crate::change::{ChangeError, derive_change_state, resolve_touch_node};
use crate::constant::{
    INSERT_CHANGE_NODE_SQL, INSERT_CHANGE_OVERRIDE_SQL, INSERT_CHANGE_SQL, SELECT_CHANGE_NODES_SQL,
    SELECT_CHANGE_OVERRIDES_SQL, SELECT_CHANGE_SQL, SELECT_OPEN_CHANGE_NODES_SQL,
    SELECT_OPEN_CHANGE_OVERRIDES_SQL, SELECT_OPEN_CHANGES_SQL, UPDATE_CHANGE_ABANDONED_SQL,
    UPDATE_CHANGE_CLOSED_SQL, UPDATE_CHANGE_LEASE_SQL,
};
use crate::graph;
use crate::model::Model;
use crate::query;

use super::reporters::load_inputs;
use super::{
    Store, StoreError, encode_timestamp, encode_timestamp_nanoseconds, load_rows, lock_connection,
    select_optional_row, serde_serialization_error,
};

/// A full `changes` row including its stored lifecycle state.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ChangeRow {
    id: String,
    intent: String,
    actor: String,
    owner_token_id: String,
    state: ChangeState,
    opened_at: Timestamp,
    expires_at: Timestamp,
    lease_seconds: u32,
    closed_at: Option<Timestamp>,
    override_reason: Option<String>,
    expires_at_unix_nanoseconds: i64,
}

/// One stored `change_nodes` row.
#[derive(Debug, Clone, Deserialize)]
struct ChangeNodeRow {
    change_id: String,
    node_id: String,
    touch_text: String,
}

/// One stored `change_overrides` row.
#[derive(Debug, Clone, Deserialize)]
struct ChangeOverrideRow {
    change_id: String,
    overridden_change_id: String,
}

fn select_existing_change(connection: &Connection, id: &str) -> Result<ChangeRow, StoreError> {
    select_optional_row::<ChangeRow>(connection, SELECT_CHANGE_SQL, id)?
        .ok_or_else(|| ChangeError::NotFound { id: id.to_owned() }.into())
}

fn collect_change_touches(nodes: &[ChangeNodeRow], change_id: &str) -> Vec<ChangeTouch> {
    nodes
        .iter()
        .filter(|row| row.change_id == change_id)
        .map(|row| ChangeTouch {
            text: row.touch_text.clone(),
            node: NodeId(row.node_id.clone()),
        })
        .collect()
}

fn collect_change_overrides(overrides: &[ChangeOverrideRow], change_id: &str) -> Vec<String> {
    overrides
        .iter()
        .filter(|row| row.change_id == change_id)
        .map(|row| row.overridden_change_id.clone())
        .collect()
}

fn build_change(
    row: ChangeRow,
    touches: Vec<ChangeTouch>,
    overrides: Vec<String>,
    now: Timestamp,
) -> Change {
    let state = derive_change_state(row.state, row.expires_at, now);
    Change {
        id: row.id,
        intent: row.intent,
        actor: row.actor,
        state,
        touches,
        owner_token_id: row.owner_token_id,
        opened_at: row.opened_at,
        expires_at: row.expires_at,
        lease_seconds: row.lease_seconds,
        closed_at: row.closed_at,
        override_reason: row.override_reason,
        overrides,
    }
}

fn assemble_change(
    connection: &Connection,
    row: ChangeRow,
    now: Timestamp,
) -> Result<Change, StoreError> {
    let nodes = load_rows::<ChangeNodeRow>(
        connection,
        SELECT_CHANGE_NODES_SQL,
        params![row.id.as_str()],
    )?;
    let overrides = load_rows::<ChangeOverrideRow>(
        connection,
        SELECT_CHANGE_OVERRIDES_SQL,
        params![row.id.as_str()],
    )?;
    let touches = collect_change_touches(&nodes, &row.id);
    let change_overrides = collect_change_overrides(&overrides, &row.id);
    Ok(build_change(row, touches, change_overrides, now))
}

fn load_effective_open_changes(
    connection: &Connection,
    now: Timestamp,
) -> Result<Vec<Change>, StoreError> {
    let rows = load_rows::<ChangeRow>(
        connection,
        SELECT_OPEN_CHANGES_SQL,
        params![encode_timestamp_nanoseconds(now)],
    )?;
    let nodes = load_rows::<ChangeNodeRow>(
        connection,
        SELECT_OPEN_CHANGE_NODES_SQL,
        params![encode_timestamp_nanoseconds(now)],
    )?;
    let overrides = load_rows::<ChangeOverrideRow>(
        connection,
        SELECT_OPEN_CHANGE_OVERRIDES_SQL,
        params![encode_timestamp_nanoseconds(now)],
    )?;
    let open_rows = rows
        .into_iter()
        .filter(|row| derive_change_state(row.state, row.expires_at, now) == ChangeState::Open);
    let mut changes = Vec::new();
    for row in open_rows {
        let touches = collect_change_touches(&nodes, &row.id);
        let change_overrides = collect_change_overrides(&overrides, &row.id);
        changes.push(build_change(row, touches, change_overrides, now));
    }
    Ok(changes)
}

fn resolve_change_touches(
    model: &Model,
    touch_texts: &[String],
) -> Result<Vec<ChangeTouch>, ChangeError> {
    let mut touches = Vec::with_capacity(touch_texts.len());
    for touch_text in touch_texts {
        let node = resolve_touch_node(model, touch_text)?;
        touches.push(ChangeTouch {
            text: touch_text.clone(),
            node,
        });
    }
    touches.sort_by(|left, right| left.text.cmp(&right.text));
    touches.dedup_by(|left, right| left.text == right.text);
    Ok(touches)
}

fn collect_touch_nodes(touches: &[ChangeTouch]) -> Vec<NodeId> {
    touches.iter().map(|touch| touch.node.clone()).collect()
}

fn find_conflicting_change_ids(
    model: &Model,
    new_touches: &[ChangeTouch],
    open_changes: &[Change],
) -> Vec<String> {
    let new_roots = collect_touch_nodes(new_touches);
    let new_blast_radius = query::compute_blast_radius(model, &new_roots);
    let mut conflicts = Vec::new();
    for change in open_changes {
        let roots = collect_touch_nodes(&change.touches);
        let blast_radius = query::compute_blast_radius(model, &roots);
        if !new_blast_radius.is_disjoint(&blast_radius) {
            conflicts.push(change.id.clone());
        }
    }
    conflicts.sort();
    conflicts
}

fn validate_change_request(request: &ChangeOpenRequest) -> Result<(), ChangeError> {
    if request.touches.is_empty() {
        return Err(ChangeError::EmptyTouches);
    }
    if request.intent.trim().is_empty() {
        return Err(ChangeError::EmptyIntent);
    }
    if request.actor.trim().is_empty() {
        return Err(ChangeError::EmptyActor);
    }
    validate_change_override_reason(request.override_reason.as_deref())
}

fn validate_change_override_reason(override_reason: Option<&str>) -> Result<(), ChangeError> {
    if override_reason.is_some_and(|reason| reason.trim().is_empty()) {
        return Err(ChangeError::EmptyOverrideReason);
    }
    Ok(())
}

fn validate_change_lease(lease_seconds: u32, max_lease_seconds: u32) -> Result<(), ChangeError> {
    if lease_seconds == 0 || lease_seconds > max_lease_seconds {
        return Err(ChangeError::InvalidLease { max_lease_seconds });
    }
    Ok(())
}

fn ensure_change_open_and_owned(
    row: &ChangeRow,
    caller_token_id: &str,
    is_admin: bool,
    now: Timestamp,
) -> Result<(), ChangeError> {
    if !is_admin && row.owner_token_id != caller_token_id {
        return Err(ChangeError::Forbidden { id: row.id.clone() });
    }
    let state = derive_change_state(row.state, row.expires_at, now);
    if state != ChangeState::Open {
        return Err(ChangeError::NotOpen { id: row.id.clone() });
    }
    Ok(())
}

fn insert_change_row(connection: &Connection, row: &ChangeRow) -> Result<(), StoreError> {
    let named = to_params_named(row).map_err(serde_serialization_error)?;
    connection.execute(INSERT_CHANGE_SQL, named.to_slice().as_slice())?;
    Ok(())
}

fn insert_change_touches(
    connection: &Connection,
    change_id: &str,
    touches: &[ChangeTouch],
) -> Result<(), StoreError> {
    for touch in touches {
        connection.execute(
            INSERT_CHANGE_NODE_SQL,
            params![change_id, touch.node.0.as_str(), touch.text.as_str()],
        )?;
    }
    Ok(())
}

fn insert_change_overrides(
    connection: &Connection,
    change_id: &str,
    overrides: &[String],
) -> Result<(), StoreError> {
    for override_id in overrides {
        connection.execute(
            INSERT_CHANGE_OVERRIDE_SQL,
            params![change_id, override_id.as_str()],
        )?;
    }
    Ok(())
}

impl Store {
    /// Opens a coordination change atomically with the store's core
    /// configuration, resolving its touches, refusing overlaps with
    /// effective-open changes, recording any overrides and returning the
    /// grouped blast radius computed from the same model.
    pub fn open_change(
        &self,
        request: &ChangeOpenRequest,
        owner_token_id: &str,
        now: Timestamp,
        server_boot: Timestamp,
    ) -> Result<ChangeOpenResponse, StoreError> {
        validate_change_request(request)?;
        let lease_seconds = request
            .lease_seconds
            .unwrap_or(self.config.change_lease_seconds);
        validate_change_lease(lease_seconds, self.config.max_change_lease_seconds)?;
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let inputs = load_inputs(&transaction)?;
        let model = graph::build_model(&inputs, now, server_boot, &self.config);
        let touches = resolve_change_touches(&model, &request.touches)?;
        let open_changes = load_effective_open_changes(&transaction, now)?;
        let conflicts = find_conflicting_change_ids(&model, &touches, &open_changes);
        if !conflicts.is_empty() && request.override_reason.is_none() {
            return Err(ChangeError::Conflict { conflicts }.into());
        }
        let expires_at = now.add_seconds(lease_seconds);
        let row = ChangeRow {
            id: Uuid::new_v4().to_string(),
            intent: request.intent.clone(),
            actor: request.actor.clone(),
            owner_token_id: owner_token_id.to_owned(),
            state: ChangeState::Open,
            opened_at: now,
            expires_at,
            lease_seconds,
            closed_at: None,
            override_reason: request.override_reason.clone(),
            expires_at_unix_nanoseconds: encode_timestamp_nanoseconds(expires_at),
        };
        insert_change_row(&transaction, &row)?;
        insert_change_touches(&transaction, &row.id, &touches)?;
        insert_change_overrides(&transaction, &row.id, &conflicts)?;
        let roots = collect_touch_nodes(&touches);
        let blast_radius = query::compute_blast_radius_sources(&model, &roots);
        let change = build_change(row, touches, conflicts, now);
        transaction.commit()?;
        Ok(ChangeOpenResponse {
            change,
            blast_radius,
        })
    }

    /// Lists the changes that are effectively open at `now`, ordered by ID.
    pub fn list_open_changes(&self, now: Timestamp) -> Result<Vec<Change>, StoreError> {
        let connection = lock_connection(&self.connection)?;
        load_effective_open_changes(&connection, now)
    }

    /// Reads one change by ID, deriving an expired open lease as abandoned.
    pub fn get_change(&self, id: &str, now: Timestamp) -> Result<Change, StoreError> {
        let connection = lock_connection(&self.connection)?;
        let row = select_existing_change(&connection, id)?;
        assemble_change(&connection, row, now)
    }

    /// Renews an open change's lease for its owner token or an admin.
    pub fn renew_change(
        &self,
        id: &str,
        caller_token_id: &str,
        is_admin: bool,
        lease_seconds: Option<u32>,
        now: Timestamp,
    ) -> Result<Change, StoreError> {
        let max_lease_seconds = self.config.max_change_lease_seconds;
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut row = select_existing_change(&transaction, id)?;
        ensure_change_open_and_owned(&row, caller_token_id, is_admin, now)?;
        let lease_seconds = lease_seconds.unwrap_or(row.lease_seconds);
        validate_change_lease(lease_seconds, max_lease_seconds)?;
        let expires_at = now.add_seconds(lease_seconds);
        let expires_at_text = encode_timestamp(expires_at)?;
        let expires_at_unix_nanoseconds = encode_timestamp_nanoseconds(expires_at);
        transaction.execute(
            UPDATE_CHANGE_LEASE_SQL,
            params![
                id,
                expires_at_text.as_str(),
                expires_at_unix_nanoseconds,
                lease_seconds
            ],
        )?;
        row.expires_at = expires_at;
        row.expires_at_unix_nanoseconds = expires_at_unix_nanoseconds;
        row.lease_seconds = lease_seconds;
        let change = assemble_change(&transaction, row, now)?;
        transaction.commit()?;
        Ok(change)
    }

    /// Closes an open change for its owner token or an admin.
    pub fn close_change(
        &self,
        id: &str,
        caller_token_id: &str,
        is_admin: bool,
        now: Timestamp,
    ) -> Result<Change, StoreError> {
        self.finish_change(
            UPDATE_CHANGE_CLOSED_SQL,
            ChangeState::Closed,
            id,
            caller_token_id,
            is_admin,
            now,
        )
    }

    /// Abandons an open change for its owner token or an admin.
    pub fn abandon_change(
        &self,
        change_id: &str,
        requester_token_id: &str,
        is_admin: bool,
        now: Timestamp,
    ) -> Result<Change, StoreError> {
        self.finish_change(
            UPDATE_CHANGE_ABANDONED_SQL,
            ChangeState::Abandoned,
            change_id,
            requester_token_id,
            is_admin,
            now,
        )
    }

    /// Marks an open change closed or abandoned at `now` and returns it.
    fn finish_change(
        &self,
        update_sql: &str,
        target_state: ChangeState,
        id: &str,
        caller_token_id: &str,
        is_admin: bool,
        now: Timestamp,
    ) -> Result<Change, StoreError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut row = select_existing_change(&transaction, id)?;
        ensure_change_open_and_owned(&row, caller_token_id, is_admin, now)?;
        let closed_at_text = encode_timestamp(now)?;
        transaction.execute(update_sql, params![id, closed_at_text.as_str()])?;
        row.state = target_state;
        row.closed_at = Some(now);
        let change = assemble_change(&transaction, row, now)?;
        transaction.commit()?;
        Ok(change)
    }
}

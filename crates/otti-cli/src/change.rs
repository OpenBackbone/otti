//! Coordination change subcommands.

use std::io::Write;

use otti_api::{
    BlastRadiusSource, Change, ChangeOpenRequest, ChangeOpenResponse, ChangeRenewRequest,
    ChangeState, ChangeTouch, Timestamp,
};
use time::format_description::well_known::Rfc3339;

use crate::api::ApiClient;
use crate::cli::{
    ChangeAbandonOptions, ChangeCloseOptions, ChangeCommand, ChangeListOptions, ChangeOpenOptions,
    ChangeOptions, ChangeRenewOptions, ChangeShowOptions,
};
use crate::config::{CliConfig, load_token};
use crate::constant::{
    LINE_TERMINATOR, OUTPUT_CHANGE_ACTOR_LABEL, OUTPUT_CHANGE_BLAST_RADIUS_LABEL,
    OUTPUT_CHANGE_BLAST_RADIUS_SOURCE_LABEL, OUTPUT_CHANGE_BLOCK_SEPARATOR,
    OUTPUT_CHANGE_CLOSED_LABEL, OUTPUT_CHANGE_EXPIRES_LABEL, OUTPUT_CHANGE_FIELD_LABEL_SEPARATOR,
    OUTPUT_CHANGE_ID_LABEL, OUTPUT_CHANGE_INTENT_LABEL, OUTPUT_CHANGE_OPENED_LABEL,
    OUTPUT_CHANGE_OVERRIDE_LABEL, OUTPUT_CHANGE_OVERRIDE_REASON_LABEL,
    OUTPUT_CHANGE_STATE_ABANDONED, OUTPUT_CHANGE_STATE_CLOSED, OUTPUT_CHANGE_STATE_LABEL,
    OUTPUT_CHANGE_STATE_OPEN, OUTPUT_CHANGE_TOUCH_LABEL, OUTPUT_PATH_SEPARATOR,
    OUTPUT_STEP_SEPARATOR, PATH_CURRENT_DIRECTORY, PATH_PARENT_DIRECTORY,
    USAGE_INVALID_CHANGE_ID_PREFIX,
};
use crate::error::CliError;
use crate::output::{format_impact_entry, format_pretty_json};

/// Runs the `change` subcommand and writes formatted changes to `output`.
pub fn run_change(
    options: &ChangeOptions,
    config: &CliConfig,
    client: &ApiClient,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    validate_change_options(options)?;
    let token = load_token(&config.token_file)?;
    let text = match &options.action {
        ChangeCommand::Open(open_options) => run_change_open(open_options, &token, client)?,
        ChangeCommand::List(list_options) => run_change_list(list_options, &token, client)?,
        ChangeCommand::Show(show_options) => run_change_show(show_options, &token, client)?,
        ChangeCommand::Renew(renew_options) => run_change_renew(renew_options, &token, client)?,
        ChangeCommand::Close(close_options) => run_change_close(close_options, &token, client)?,
        ChangeCommand::Abandon(abandon_options) => {
            run_change_abandon(abandon_options, &token, client)?
        }
    };
    output.write_all(text.as_bytes())?;
    Ok(())
}

/// Builds an open request from parsed `change open` options.
pub fn build_change_open_request(options: &ChangeOpenOptions) -> ChangeOpenRequest {
    ChangeOpenRequest {
        intent: options.intent.clone(),
        actor: options.actor.clone(),
        touches: options.touch.clone(),
        lease_seconds: options.lease_seconds,
        override_reason: options.override_reason.clone(),
    }
}

/// Builds a renew request from parsed `change renew` options.
pub fn build_change_renew_request(options: &ChangeRenewOptions) -> ChangeRenewRequest {
    ChangeRenewRequest {
        lease_seconds: options.lease_seconds,
    }
}

/// Formats one change as pretty JSON or a human-readable block.
pub fn format_change(change: &Change, json: bool) -> Result<String, CliError> {
    if json {
        return format_pretty_json(change);
    }
    let block = format_change_block(change)?;
    Ok([block.as_str(), LINE_TERMINATOR].concat())
}

/// Formats an opened change with its grouped blast radius as pretty JSON or a
/// human-readable change block followed by the radius section.
pub fn format_change_open_response(
    response: &ChangeOpenResponse,
    json: bool,
) -> Result<String, CliError> {
    if json {
        return format_pretty_json(response);
    }
    let block = format_change_block(&response.change)?;
    let section = format_blast_radius_section(&response.blast_radius);
    Ok([
        block.as_str(),
        LINE_TERMINATOR,
        section.as_str(),
        LINE_TERMINATOR,
    ]
    .concat())
}

/// Formats one blast-radius source and its affected entries, reusing the
/// existing impact path formatting.
pub fn format_blast_radius_source(source: &BlastRadiusSource) -> String {
    let header = [
        OUTPUT_CHANGE_BLAST_RADIUS_SOURCE_LABEL,
        OUTPUT_CHANGE_FIELD_LABEL_SEPARATOR,
        source.public_id.as_str(),
        OUTPUT_PATH_SEPARATOR,
        source.node.0.as_str(),
    ]
    .concat();
    let mut lines = vec![header];
    lines.extend(source.entries.iter().map(format_impact_entry));
    lines.join(LINE_TERMINATOR)
}

fn format_blast_radius_section(sources: &[BlastRadiusSource]) -> String {
    let header = [OUTPUT_CHANGE_BLAST_RADIUS_LABEL, OUTPUT_STEP_SEPARATOR].concat();
    let mut lines = vec![header];
    lines.extend(sources.iter().map(format_blast_radius_source));
    lines.join(LINE_TERMINATOR)
}

/// Formats effective-open changes as pretty JSON or human-readable blocks.
pub fn format_change_list(changes: &[Change], json: bool) -> Result<String, CliError> {
    if json {
        return format_pretty_json(&changes);
    }
    if changes.is_empty() {
        return Ok(String::new());
    }
    let blocks = changes
        .iter()
        .map(format_change_block)
        .collect::<Result<Vec<_>, _>>()?;
    Ok([
        blocks.join(OUTPUT_CHANGE_BLOCK_SEPARATOR).as_str(),
        LINE_TERMINATOR,
    ]
    .concat())
}

fn run_change_open(
    options: &ChangeOpenOptions,
    token: &str,
    client: &ApiClient,
) -> Result<String, CliError> {
    let request = build_change_open_request(options);
    let response = client.open_change(token, &request)?;
    format_change_open_response(&response, options.json)
}

fn run_change_list(
    options: &ChangeListOptions,
    token: &str,
    client: &ApiClient,
) -> Result<String, CliError> {
    let changes = client.list_changes(token)?;
    format_change_list(&changes, options.json)
}

fn run_change_show(
    options: &ChangeShowOptions,
    token: &str,
    client: &ApiClient,
) -> Result<String, CliError> {
    let change = client.get_change(token, &options.id)?;
    format_change(&change, options.json)
}

fn run_change_renew(
    options: &ChangeRenewOptions,
    token: &str,
    client: &ApiClient,
) -> Result<String, CliError> {
    let request = build_change_renew_request(options);
    let change = client.renew_change(token, &options.id, &request)?;
    format_change(&change, options.json)
}

fn run_change_close(
    options: &ChangeCloseOptions,
    token: &str,
    client: &ApiClient,
) -> Result<String, CliError> {
    let change = client.close_change(token, &options.id)?;
    format_change(&change, options.json)
}

fn run_change_abandon(
    options: &ChangeAbandonOptions,
    token: &str,
    client: &ApiClient,
) -> Result<String, CliError> {
    let change = client.abandon_change(token, &options.id)?;
    format_change(&change, options.json)
}

fn format_change_block(change: &Change) -> Result<String, CliError> {
    let mut lines = vec![
        format_change_field(OUTPUT_CHANGE_ID_LABEL, &change.id),
        format_change_field(OUTPUT_CHANGE_STATE_LABEL, format_change_state(change.state)),
        format_change_field(OUTPUT_CHANGE_INTENT_LABEL, &change.intent),
        format_change_field(OUTPUT_CHANGE_ACTOR_LABEL, &change.actor),
    ];
    for touch in &change.touches {
        lines.push(format_change_touch(touch));
    }
    lines.push(format_change_field(
        OUTPUT_CHANGE_OPENED_LABEL,
        &format_timestamp(&change.opened_at)?,
    ));
    lines.push(format_change_field(
        OUTPUT_CHANGE_EXPIRES_LABEL,
        &format_timestamp(&change.expires_at)?,
    ));
    append_optional_closed(&mut lines, change)?;
    append_overrides(&mut lines, change);
    append_override_reason(&mut lines, change);
    Ok(lines.join(LINE_TERMINATOR))
}

fn append_optional_closed(lines: &mut Vec<String>, change: &Change) -> Result<(), CliError> {
    let Some(closed_at) = &change.closed_at else {
        return Ok(());
    };
    let closed_text = format_timestamp(closed_at)?;
    lines.push(format_change_field(
        OUTPUT_CHANGE_CLOSED_LABEL,
        &closed_text,
    ));
    Ok(())
}

fn append_overrides(lines: &mut Vec<String>, change: &Change) {
    for override_id in &change.overrides {
        lines.push(format_change_field(
            OUTPUT_CHANGE_OVERRIDE_LABEL,
            override_id,
        ));
    }
}

fn append_override_reason(lines: &mut Vec<String>, change: &Change) {
    let Some(reason) = &change.override_reason else {
        return;
    };
    lines.push(format_change_field(
        OUTPUT_CHANGE_OVERRIDE_REASON_LABEL,
        reason,
    ));
}

fn format_change_field(label: &str, value: &str) -> String {
    [label, OUTPUT_CHANGE_FIELD_LABEL_SEPARATOR, value].concat()
}

fn format_change_touch(touch: &ChangeTouch) -> String {
    [
        OUTPUT_CHANGE_TOUCH_LABEL,
        OUTPUT_CHANGE_FIELD_LABEL_SEPARATOR,
        touch.text.as_str(),
        OUTPUT_PATH_SEPARATOR,
        touch.node.0.as_str(),
    ]
    .concat()
}

fn format_change_state(state: ChangeState) -> &'static str {
    match state {
        ChangeState::Open => OUTPUT_CHANGE_STATE_OPEN,
        ChangeState::Closed => OUTPUT_CHANGE_STATE_CLOSED,
        ChangeState::Abandoned => OUTPUT_CHANGE_STATE_ABANDONED,
    }
}

fn validate_change_options(options: &ChangeOptions) -> Result<(), CliError> {
    let change_id = match &options.action {
        ChangeCommand::Show(show_options) => show_options.id.as_str(),
        ChangeCommand::Renew(renew_options) => renew_options.id.as_str(),
        ChangeCommand::Close(close_options) => close_options.id.as_str(),
        ChangeCommand::Abandon(abandon_options) => abandon_options.id.as_str(),
        ChangeCommand::Open(_) | ChangeCommand::List(_) => return Ok(()),
    };
    validate_change_id(change_id)
}

fn validate_change_id(change_id: &str) -> Result<(), CliError> {
    let is_invalid = change_id.is_empty()
        || change_id == PATH_CURRENT_DIRECTORY
        || change_id == PATH_PARENT_DIRECTORY;
    if !is_invalid {
        return Ok(());
    }
    Err(CliError::Usage(build_invalid_change_id_message(change_id)))
}

fn build_invalid_change_id_message(change_id: &str) -> String {
    [USAGE_INVALID_CHANGE_ID_PREFIX, change_id].concat()
}

fn format_timestamp(timestamp: &Timestamp) -> Result<String, CliError> {
    timestamp
        .0
        .format(&Rfc3339)
        .map_err(|error| CliError::TimestampFormat(error.to_string()))
}

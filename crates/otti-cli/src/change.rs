//! Coordination change subcommands.

use std::io::Write;

use otti_api::{Change, ChangeOpenRequest, ChangeRenewRequest};

use crate::api::ApiClient;
use crate::cli::{ChangeOpenOptions, ChangeOptions, ChangeRenewOptions};
use crate::config::CliConfig;
use crate::error::CliError;

/// Runs the `change` subcommand and writes formatted changes to `output`.
pub fn run_change(
    _options: &ChangeOptions,
    _config: &CliConfig,
    _client: &ApiClient,
    _output: &mut dyn Write,
) -> Result<(), CliError> {
    todo!()
}

/// Builds an open request from parsed `change open` options.
pub fn build_change_open_request(_options: &ChangeOpenOptions) -> ChangeOpenRequest {
    todo!()
}

/// Builds a renew request from parsed `change renew` options.
pub fn build_change_renew_request(_options: &ChangeRenewOptions) -> ChangeRenewRequest {
    todo!()
}

/// Formats one change as pretty JSON or a human-readable block.
pub fn format_change(_change: &Change, _json: bool) -> Result<String, CliError> {
    todo!()
}

/// Formats effective-open changes as pretty JSON or human-readable blocks.
pub fn format_change_list(_changes: &[Change], _json: bool) -> Result<String, CliError> {
    todo!()
}

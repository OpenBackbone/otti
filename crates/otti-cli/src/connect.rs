//! Server connection flow for `otti connect`.

use std::io::Write;
use std::path::Path;

use crate::cli::ConnectOptions;
use crate::error::CliError;

/// Connects to the server at the URL in `options`, verifies the token file and
/// writes the CLI configuration file.
pub fn run_connect(
    _options: &ConnectOptions,
    _token_file: Option<&Path>,
    _get_environment_variable: &dyn Fn(&str) -> Option<String>,
    _current_directory: &Path,
    _output: &mut dyn Write,
) -> Result<(), CliError> {
    todo!()
}

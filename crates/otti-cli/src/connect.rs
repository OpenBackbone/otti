//! Server connection flow for `otti connect`.

use std::io::Write;
use std::path::{Path, PathBuf};

use otti_api::{
    PrivateDirectoryPolicy, ensure_private_directory, serialize_yaml, write_private_file,
};

use crate::api::ApiClient;
use crate::cli::ConnectOptions;
use crate::config::{ConfigError, ConfigFile, get_config_file_path, load_token};
use crate::constant::{
    CLI_CONFIG_FORMAT, LINE_TERMINATOR, USAGE_CONNECT_REQUIRES_TOKEN_FILE_MESSAGE,
};
use crate::error::CliError;

/// Connects to the server at the URL in `options`, verifies the token file and
/// writes the CLI configuration file.
pub fn run_connect(
    options: &ConnectOptions,
    token_file: Option<&Path>,
    get_environment_variable: &dyn Fn(&str) -> Option<String>,
    current_directory: &Path,
    output: &mut dyn Write,
) -> Result<(), CliError> {
    let Some(token_file) = token_file else {
        return Err(CliError::Usage(
            USAGE_CONNECT_REQUIRES_TOKEN_FILE_MESSAGE.to_owned(),
        ));
    };
    let token_path = resolve_token_file_path(token_file, current_directory);
    let token = load_token(&token_path)?;
    let client = ApiClient::new(options.url.clone());
    client.get_meta()?;
    client.list_changes(&token)?;
    let config_path = get_config_file_path(get_environment_variable)?;
    let config = ConfigFile {
        format: CLI_CONFIG_FORMAT,
        server: Some(options.url.to_string()),
        token_file: Some(token_path),
    };
    let yaml = serialize_yaml(&config).map_err(ConfigError::from)?;
    write_config_file(&config_path, &yaml)?;
    write_config_path(output, &config_path)
}

fn resolve_token_file_path(token_file: &Path, current_directory: &Path) -> PathBuf {
    if token_file.is_absolute() {
        return token_file.to_path_buf();
    }
    current_directory.join(token_file)
}

fn write_config_file(config_path: &Path, yaml: &str) -> Result<(), ConfigError> {
    if let Some(parent) = config_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_private_directory(parent, PrivateDirectoryPolicy::CreateOnly).map_err(|source| {
            ConfigError::ConfigWrite {
                path: config_path.to_path_buf(),
                source,
            }
        })?;
    }
    write_private_file(config_path, yaml).map_err(|source| ConfigError::ConfigWrite {
        path: config_path.to_path_buf(),
        source,
    })
}

fn write_config_path(output: &mut dyn Write, config_path: &Path) -> Result<(), CliError> {
    output.write_all(config_path.to_string_lossy().as_bytes())?;
    output.write_all(LINE_TERMINATOR.as_bytes())?;
    Ok(())
}

//! Agent state directory, token storage and join enrollment.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use otti_api::JoinRequest;

use crate::api::AgentApi;
use crate::constant::{
    COLLECT_TOKEN_FILE_NAME, IDENTITY_FILE_NAME, PRIVATE_DIRECTORY_MODE, PRIVATE_FILE_MODE,
    STATE_FILE_NAME_MISSING_MESSAGE, STATE_FILE_TEMP_SUFFIX, STATE_PATH_NOT_DIRECTORY_MESSAGE,
};
use crate::error::AgentError;

/// Agent state directory and its token and identity files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentState {
    state_dir: PathBuf,
}

/// Errors reading or writing agent state.
#[derive(Debug, thiserror::Error)]
pub enum StateError {
    /// A state file or directory operation failed.
    #[error("I/O error at {path}: {source}")]
    Io {
        /// The path whose operation failed.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The collect token file is empty or has invalid contents.
    #[error("collect token file {path} is invalid")]
    InvalidCollectToken {
        /// Path of the invalid collect token file.
        path: PathBuf,
    },
}

impl AgentState {
    /// Opens the state directory at `state_dir`, creating it with private
    /// permissions if it does not exist.
    pub fn open(state_dir: &Path) -> Result<Self, StateError> {
        create_private_directory(state_dir).map_err(|source| StateError::Io {
            path: state_dir.to_path_buf(),
            source,
        })?;
        Ok(Self {
            state_dir: state_dir.to_path_buf(),
        })
    }

    /// Returns the state directory path.
    pub fn get_state_directory(&self) -> &Path {
        &self.state_dir
    }

    /// Returns the path of the collect token file.
    pub fn get_collect_token_path(&self) -> PathBuf {
        self.state_dir.join(COLLECT_TOKEN_FILE_NAME)
    }

    /// Returns the path of the persisted weak identity file.
    pub fn get_identity_path(&self) -> PathBuf {
        self.state_dir.join(IDENTITY_FILE_NAME)
    }

    /// Reads the stored collect token, or `None` when no token file exists.
    pub fn load_collect_token(&self) -> Result<Option<String>, StateError> {
        let path = self.get_collect_token_path();
        let contents = match fs::read_to_string(&path) {
            Ok(contents) => contents,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(StateError::Io { path, source }),
        };
        let token = contents.trim();
        if token.is_empty() {
            return Err(StateError::InvalidCollectToken { path });
        }
        Ok(Some(token.to_owned()))
    }

    /// Atomically writes the collect token with mode `0600`.
    pub fn store_collect_token(&self, token: &str) -> Result<(), StateError> {
        let path = self.get_collect_token_path();
        let token = token.trim();
        if token.is_empty() {
            return Err(StateError::InvalidCollectToken { path });
        }
        write_private_file(&path, token).map_err(|source| StateError::Io { path, source })
    }
}

/// Returns the stored collect token, or exchanges the configured join token
/// for one, verifies the returned reporter ID and stores the collect token.
pub fn ensure_collect_token(
    state: &AgentState,
    reporter_id: &str,
    join_token: Option<&str>,
    api: &dyn AgentApi,
) -> Result<String, AgentError> {
    if let Some(token) = state.load_collect_token()? {
        return Ok(token);
    }
    let Some(join_token) = join_token.map(str::trim).filter(|value| !value.is_empty()) else {
        return Err(AgentError::MissingCollectToken(
            state.get_collect_token_path(),
        ));
    };
    let request = JoinRequest {
        identity_hash: reporter_id.to_owned(),
    };
    let response = api.exchange_join_token(join_token, &request)?;
    let got = response.reporter_id.0;
    if got != reporter_id {
        return Err(AgentError::ReporterIdMismatch {
            expected: reporter_id.to_owned(),
            got,
        });
    }
    state.store_collect_token(&response.token)?;
    Ok(response.token)
}

/// Creates `path` if needed and enforces the private directory mode.
pub(crate) fn create_private_directory(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    if !fs::metadata(path)?.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            STATE_PATH_NOT_DIRECTORY_MESSAGE,
        ));
    }
    fs::set_permissions(path, fs::Permissions::from_mode(PRIVATE_DIRECTORY_MODE))
}

/// Atomically replaces `path` with `contents` using a private temporary file.
pub(crate) fn write_private_file(path: &Path, contents: &str) -> io::Result<()> {
    let Some(file_name) = path.file_name() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            STATE_FILE_NAME_MISSING_MESSAGE,
        ));
    };
    let mut temp_name = file_name.to_os_string();
    temp_name.push(STATE_FILE_TEMP_SUFFIX);
    let temp_path = path.with_file_name(temp_name);
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(PRIVATE_FILE_MODE)
        .open(&temp_path)?;
    let write_result = write_private_temp_file(&mut file, &temp_path, contents);
    drop(file);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }
    let rename_result = fs::rename(&temp_path, path);
    if rename_result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    rename_result
}

fn write_private_temp_file(file: &mut File, temp_path: &Path, contents: &str) -> io::Result<()> {
    fs::set_permissions(temp_path, fs::Permissions::from_mode(PRIVATE_FILE_MODE))?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()
}

//! Agent state directory, token storage and join enrollment.

use std::io;
use std::path::{Path, PathBuf};

use otti_api::JoinRequest;
use otti_shared::private_file::{
    PrivateDirectoryPolicy, TokenFileError, ensure_private_directory, read_token_file,
    write_private_file,
};

use crate::api::AgentApi;
use otti_shared::constant::IDENTITY_FILE_NAME;

use crate::constant::COLLECT_TOKEN_FILE_NAME;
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
        ensure_private_directory(state_dir, PrivateDirectoryPolicy::Enforce).map_err(|source| {
            StateError::Io {
                path: state_dir.to_path_buf(),
                source,
            }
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
        match read_token_file(&path) {
            Ok(token) => Ok(Some(token)),
            Err(TokenFileError::Io { source, .. }) if source.kind() == io::ErrorKind::NotFound => {
                Ok(None)
            }
            Err(TokenFileError::Io { source, .. })
                if source.kind() == io::ErrorKind::InvalidData =>
            {
                Err(StateError::InvalidCollectToken { path })
            }
            Err(TokenFileError::Io { source, .. }) => Err(StateError::Io { path, source }),
            Err(TokenFileError::Empty { .. } | TokenFileError::ContainsWhitespace { .. }) => {
                Err(StateError::InvalidCollectToken { path })
            }
        }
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

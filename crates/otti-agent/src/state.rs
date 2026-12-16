//! Agent state directory, token storage and join enrollment.

use std::path::{Path, PathBuf};

use crate::api::AgentApi;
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
        let _ = state_dir;
        todo!()
    }

    /// Returns the state directory path.
    pub fn get_state_directory(&self) -> &Path {
        todo!()
    }

    /// Returns the path of the collect token file.
    pub fn get_collect_token_path(&self) -> PathBuf {
        todo!()
    }

    /// Returns the path of the persisted weak identity file.
    pub fn get_identity_path(&self) -> PathBuf {
        todo!()
    }

    /// Reads the stored collect token, or `None` when no token file exists.
    pub fn load_collect_token(&self) -> Result<Option<String>, StateError> {
        todo!()
    }

    /// Atomically writes the collect token with mode `0600`.
    pub fn store_collect_token(&self, token: &str) -> Result<(), StateError> {
        let _ = token;
        todo!()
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
    let _ = (state, reporter_id, join_token, api);
    todo!()
}

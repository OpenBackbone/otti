//! Application directory lookup shared by the Otti binaries.

use std::path::PathBuf;

use etcetera::HomeDirError;

/// State and configuration directories of one Otti application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirectories {
    /// Directory holding application state files, when the platform has one.
    pub state_dir: Option<PathBuf>,
    /// Directory holding application configuration files.
    pub config_dir: PathBuf,
}

/// Returns the state and configuration directories for the Otti application
/// named `app_name`.
pub fn get_app_directories(_app_name: &str) -> Result<AppDirectories, HomeDirError> {
    todo!()
}

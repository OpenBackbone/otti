//! Application directory lookup shared by the Otti binaries.

use std::path::PathBuf;

use etcetera::{AppStrategy, AppStrategyArgs, HomeDirError, choose_app_strategy};

use crate::constant::{APP_AUTHOR, APP_TOP_LEVEL_DOMAIN};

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
pub fn get_app_directories(app_name: &str) -> Result<AppDirectories, HomeDirError> {
    let strategy_args = AppStrategyArgs {
        top_level_domain: APP_TOP_LEVEL_DOMAIN.to_owned(),
        author: APP_AUTHOR.to_owned(),
        app_name: app_name.to_owned(),
    };
    let strategy = choose_app_strategy(strategy_args)?;
    Ok(AppDirectories {
        state_dir: strategy.state_dir(),
        config_dir: strategy.config_dir(),
    })
}

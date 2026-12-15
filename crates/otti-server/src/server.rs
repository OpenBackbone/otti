//! Running the HTTP server and backing up its database.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use otti_core::store::Store;

use crate::bootstrap::ensure_admin_token;
use crate::cli::CommandLineError;
use crate::config::ServerConfig;
use crate::constant::{
    DATABASE_FILE_NAME, SERVER_LISTENING_LOG_PREFIX, SHUTDOWN_SIGNAL_ERROR_MESSAGE,
};
use crate::router::build_router;
use crate::state::{AppState, Clock, SystemClock};

/// Ensures the bootstrap admin token file with [`crate::bootstrap::ensure_admin_token`],
/// then runs the HTTP server until ctrl-c or SIGTERM and shuts down gracefully.
pub async fn serve_server(config: ServerConfig) -> Result<(), CommandLineError> {
    std::fs::create_dir_all(&config.state_dir)?;
    let database_path = get_database_path(&config);
    let store = Arc::new(Store::open_with_config(
        &database_path,
        config.core.clone(),
    )?);
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let server_boot = clock.get_now();
    ensure_admin_token(store.as_ref(), &config, server_boot)?;
    let bind_address = config.bind_address;
    let state = AppState::build(store, config, clock, server_boot);
    let router = build_router(state);
    let listener = tokio::net::TcpListener::bind(bind_address).await?;
    let listen_address = listener.local_addr()?;
    eprintln!("{SERVER_LISTENING_LOG_PREFIX}{listen_address}");
    axum::serve(listener, router)
        .with_graceful_shutdown(wait_for_shutdown_signal())
        .await?;
    Ok(())
}

/// Writes a consistent backup of the database in the configured state
/// directory to `target_path`.
pub fn backup_database(config: &ServerConfig, target_path: &Path) -> Result<(), CommandLineError> {
    let database_path = get_database_path(config);
    if !database_path.exists() {
        return Err(CommandLineError::DatabaseMissing(database_path));
    }
    let store = Store::open_with_config(&database_path, config.core.clone())?;
    store.backup(target_path)?;
    Ok(())
}

/// Resolves on the first ctrl-c or SIGTERM received by the process.
pub async fn wait_for_shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect(SHUTDOWN_SIGNAL_ERROR_MESSAGE);
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect(SHUTDOWN_SIGNAL_ERROR_MESSAGE)
            .recv()
            .await;
    };
    #[cfg(unix)]
    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
    #[cfg(not(unix))]
    ctrl_c.await;
}

/// Returns the database path inside the configured state directory.
fn get_database_path(config: &ServerConfig) -> PathBuf {
    config.state_dir.join(DATABASE_FILE_NAME)
}

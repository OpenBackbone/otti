//! Bootstrap admin token written to the state directory on first start.

use std::path::PathBuf;

use otti_api::Timestamp;
use otti_core::store::{Store, StoreError};

use crate::config::ServerConfig;
use crate::constant::ADMIN_TOKEN_FILE_NAME;

/// A failure preparing the bootstrap admin token file.
#[derive(Debug, thiserror::Error)]
pub enum BootstrapError {
    /// A file or directory operation failed.
    #[error("I/O error at {path}: {source}")]
    Io {
        /// The path whose operation failed.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The admin token file has permissions wider than `0600`.
    #[error("admin token file {path} has mode {mode:o}, wider than 0600")]
    PermissionsTooWide {
        /// Path of the admin token file.
        path: PathBuf,
        /// Permission bits found on the file.
        mode: u32,
    },
    /// The database records a bootstrap admin token, but its file is missing.
    #[error(
        "admin token was already created but {path} is missing; restore it instead of regenerating the token"
    )]
    TokenMissing {
        /// Expected path of the admin token file.
        path: PathBuf,
    },
    /// The platform has no implemented admin token permission check.
    #[error("the admin token file is supported only on Unix platforms")]
    UnsupportedPlatform,
    /// A store operation failed.
    #[error(transparent)]
    Store(#[from] StoreError),
}

/// Returns the path of the admin token file inside the configured state
/// directory.
pub fn get_admin_token_path(config: &ServerConfig) -> PathBuf {
    config.state_dir.join(ADMIN_TOKEN_FILE_NAME)
}

/// Ensures the bootstrap admin token file exists with mode `0600`, creating the
/// token once and never regenerating it; an existing file with wider
/// permissions is refused. On non-Unix platforms this returns
/// [`BootstrapError::UnsupportedPlatform`].
pub fn ensure_admin_token(
    store: &Store,
    config: &ServerConfig,
    now: Timestamp,
) -> Result<(), BootstrapError> {
    #[cfg(unix)]
    {
        ensure_admin_token_unix(store, config, now)
    }
    #[cfg(not(unix))]
    {
        let _ = (store, config, now);
        Err(BootstrapError::UnsupportedPlatform)
    }
}

#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

#[cfg(unix)]
use crate::constant::{
    ADMIN_TOKEN_FILE_FORBIDDEN_MODE_MASK, ADMIN_TOKEN_FILE_MODE,
    ADMIN_TOKEN_FILE_PERMISSION_BITS_MASK, ADMIN_TOKEN_FILE_TRAILING_NEWLINE,
};

#[cfg(unix)]
fn check_admin_token_permissions(
    metadata: &std::fs::Metadata,
    path: &std::path::Path,
) -> Result<(), BootstrapError> {
    let mode = metadata.permissions().mode() & ADMIN_TOKEN_FILE_PERMISSION_BITS_MASK;
    if mode & ADMIN_TOKEN_FILE_FORBIDDEN_MODE_MASK != 0 {
        return Err(BootstrapError::PermissionsTooWide {
            path: path.to_path_buf(),
            mode,
        });
    }
    Ok(())
}

#[cfg(unix)]
fn write_new_admin_token(
    store: &Store,
    path: &std::path::Path,
    now: Timestamp,
) -> Result<(), BootstrapError> {
    let Some(created) = store.ensure_bootstrap_admin_token(now)? else {
        return Err(BootstrapError::TokenMissing {
            path: path.to_path_buf(),
        });
    };
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(ADMIN_TOKEN_FILE_MODE)
        .open(path)
        .map_err(|source| BootstrapError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    let contents = format!("{}{}", created.token, ADMIN_TOKEN_FILE_TRAILING_NEWLINE);
    std::io::Write::write_all(&mut file, contents.as_bytes()).map_err(|source| {
        BootstrapError::Io {
            path: path.to_path_buf(),
            source,
        }
    })?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(ADMIN_TOKEN_FILE_MODE))
        .map_err(|source| BootstrapError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    Ok(())
}

#[cfg(unix)]
fn ensure_admin_token_unix(
    store: &Store,
    config: &ServerConfig,
    now: Timestamp,
) -> Result<(), BootstrapError> {
    let path = get_admin_token_path(config);
    match std::fs::metadata(&path) {
        Ok(metadata) => check_admin_token_permissions(&metadata, &path),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
            write_new_admin_token(store, &path, now)
        }
        Err(source) => Err(BootstrapError::Io { path, source }),
    }
}

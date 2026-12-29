//! Bootstrap admin token written to the state directory on first start.

use std::path::{Path, PathBuf};

use otti_api::Timestamp;
#[cfg(unix)]
use otti_api::TokenScope;
#[cfg(unix)]
use otti_core::store::TokenRejection;
use otti_core::store::{BootstrapAdminTokenError, CreatedToken, Store, StoreError};
#[cfg(unix)]
use otti_core::token::parse_presented_token;

use crate::config::ServerConfig;
use crate::constant::ADMIN_TOKEN_FILE_NAME;

#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};

#[cfg(unix)]
use otti_shared::constant::{PERMISSION_BITS_MASK, PRIVATE_FILE_FORBIDDEN_MODE_MASK};
#[cfg(unix)]
use otti_shared::private_file::write_private_file;

#[cfg(unix)]
use crate::constant::ADMIN_TOKEN_FILE_TRAILING_NEWLINE;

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
    /// The admin token path is not a regular file, for example a symlink.
    #[error("admin token path {path} is not a regular file")]
    NotRegularFile {
        /// Path whose metadata was inspected.
        path: PathBuf,
    },
    /// The admin token file belongs to a different user.
    #[error("admin token file {path} is owned by user {owner}, expected {expected}")]
    OwnerMismatch {
        /// Path of the admin token file.
        path: PathBuf,
        /// Owner uid found on the file.
        owner: u32,
        /// Effective uid of the server process.
        expected: u32,
    },
    /// The admin token file has permissions wider than `0600`.
    #[error("admin token file {path} has mode {mode:o}, wider than 0600")]
    PermissionsTooWide {
        /// Path of the admin token file.
        path: PathBuf,
        /// Permission bits found on the file.
        mode: u32,
    },
    /// The admin token file does not hold the recorded bootstrap admin token.
    #[error("admin token file {path} does not match the recorded bootstrap admin token")]
    StaleAdminToken {
        /// Path of the admin token file.
        path: PathBuf,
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
/// token once and never regenerating it; an existing file must be private,
/// owned by the current user and hold the recorded bootstrap admin token. On
/// non-Unix platforms this returns [`BootstrapError::UnsupportedPlatform`].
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
fn check_admin_token_permissions(
    metadata: &std::fs::Metadata,
    path: &Path,
) -> Result<(), BootstrapError> {
    let mode = metadata.permissions().mode() & PERMISSION_BITS_MASK;
    if mode & PRIVATE_FILE_FORBIDDEN_MODE_MASK != 0 {
        return Err(BootstrapError::PermissionsTooWide {
            path: path.to_path_buf(),
            mode,
        });
    }
    Ok(())
}

#[cfg(unix)]
fn verify_admin_token_contents(
    store: &Store,
    path: &Path,
    now: Timestamp,
) -> Result<(), BootstrapError> {
    let contents = std::fs::read_to_string(path).map_err(|source| BootstrapError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let token = contents
        .strip_suffix(ADMIN_TOKEN_FILE_TRAILING_NEWLINE)
        .unwrap_or(&contents);
    let stale = || BootstrapError::StaleAdminToken {
        path: path.to_path_buf(),
    };
    let Ok(parsed) = parse_presented_token(token) else {
        return Err(stale());
    };
    let recorded = store.get_bootstrap_admin_token_id()?;
    if recorded.as_deref() != Some(parsed.id.as_str()) {
        return Err(stale());
    }
    match store.authenticate_token(token, now) {
        Ok(_)
        | Err(StoreError::TokenRejected(
            TokenRejection::Revoked | TokenRejection::Expired | TokenRejection::Consumed,
        )) => {}
        Err(StoreError::TokenRejected(_)) => return Err(stale()),
        Err(error) => return Err(BootstrapError::Store(error)),
    }
    let tokens = store.list_tokens()?;
    let Some(summary) = tokens.iter().find(|summary| summary.id == parsed.id) else {
        return Err(stale());
    };
    match (summary.scope, &summary.reporter_id) {
        (TokenScope::Admin, None) => Ok(()),
        _ => Err(stale()),
    }
}

#[cfg(unix)]
fn check_existing_admin_token(
    store: &Store,
    path: &Path,
    now: Timestamp,
) -> Result<(), BootstrapError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|source| BootstrapError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if !metadata.file_type().is_file() {
        return Err(BootstrapError::NotRegularFile {
            path: path.to_path_buf(),
        });
    }
    let owner = metadata.uid();
    let expected_owner = rustix::process::geteuid().as_raw();
    if owner != expected_owner {
        return Err(BootstrapError::OwnerMismatch {
            path: path.to_path_buf(),
            owner,
            expected: expected_owner,
        });
    }
    check_admin_token_permissions(&metadata, path)?;
    verify_admin_token_contents(store, path, now)
}

#[cfg(unix)]
fn write_new_admin_token(store: &Store, path: &Path, now: Timestamp) -> Result<(), BootstrapError> {
    let persist = |created: &CreatedToken| {
        let contents = format!("{}{}", created.token, ADMIN_TOKEN_FILE_TRAILING_NEWLINE);
        write_private_file(path, &contents).map_err(|source| BootstrapError::Io {
            path: path.to_path_buf(),
            source,
        })
    };
    match store.ensure_bootstrap_admin_token_with(now, persist) {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err(BootstrapError::TokenMissing {
            path: path.to_path_buf(),
        }),
        Err(BootstrapAdminTokenError::Store(error)) => Err(BootstrapError::Store(error)),
        Err(BootstrapAdminTokenError::Persist(error)) => Err(error),
    }
}

#[cfg(unix)]
fn ensure_admin_token_unix(
    store: &Store,
    config: &ServerConfig,
    now: Timestamp,
) -> Result<(), BootstrapError> {
    let path = get_admin_token_path(config);
    match std::fs::symlink_metadata(&path) {
        Ok(_) => check_existing_admin_token(store, &path, now),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
            write_new_admin_token(store, &path, now)
        }
        Err(source) => Err(BootstrapError::Io { path, source }),
    }
}

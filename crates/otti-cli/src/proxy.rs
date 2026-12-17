//! Proxy reporter identity, per-device state and report building.

use std::path::{Path, PathBuf};

use otti_api::{IdentityKey, Report, Timestamp};
use uuid::Uuid;

use crate::constant::{
    DEFAULT_INVENTORY_TTL_SECONDS, PROXY_DIRECTORY_NAME, PROXY_IDENTITY_FILE_SUFFIX,
    PROXY_REPORT_SEQUENCE, PROXY_TOKEN_FILE_SUFFIX, PROXY_TRANSPORT_METADATA_KEY,
    TRANSPORT_NAME_ADB, TRANSPORT_NAME_SSH, WEAK_IDENTITY_BYTES,
};
use crate::inventory::InventoryDevice;
use crate::probe::ProbeObservation;

/// Reporter identity and subject identity keys resolved for one proxy device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyReporterIdentity {
    /// Reporter ID derived from the machine ID or serial, or a random persisted
    /// identity.
    pub reporter_id: String,
    /// Whether `reporter_id` is a random persisted identity.
    pub identity_weak: bool,
    /// Normalized subject identity keys, deduplicated and sorted.
    pub identity_keys: Vec<IdentityKey>,
}

/// Proxy state directory holding per-device collect tokens and weak
/// identities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyState {
    state_dir: PathBuf,
}

/// Errors reading or writing proxy state.
#[derive(Debug, thiserror::Error)]
pub enum ProxyStateError {
    /// A state file or directory operation failed.
    #[error("I/O error at {path}: {source}")]
    Io {
        /// The path whose operation failed.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// A stored collect token file is empty or invalid.
    #[error("collect token file {path} is invalid")]
    InvalidCollectToken {
        /// Path of the invalid collect token file.
        path: PathBuf,
    },
    /// A persisted weak identity file has invalid contents.
    #[error("persisted identity file {path} is invalid")]
    InvalidIdentity {
        /// Path of the invalid identity file.
        path: PathBuf,
    },
    /// The operating system random source failed.
    #[error("random source failed: {0}")]
    Random(#[from] getrandom::Error),
}

impl ProxyState {
    /// Opens the proxy state under `state_dir`, creating private directories as
    /// needed.
    pub fn open(state_dir: &Path) -> Result<Self, ProxyStateError> {
        let _ = (state_dir, PROXY_DIRECTORY_NAME);
        todo!()
    }

    /// Returns the CLI state directory path.
    pub fn get_state_directory(&self) -> &Path {
        let _ = self;
        todo!()
    }

    /// Returns the proxy directory path under the CLI state directory.
    pub fn get_proxy_directory(&self) -> PathBuf {
        let _ = (self, PROXY_DIRECTORY_NAME);
        todo!()
    }

    /// Returns the collect token path of `device_name`.
    pub fn get_token_path(&self, device_name: &str) -> PathBuf {
        let _ = (self, device_name, PROXY_TOKEN_FILE_SUFFIX);
        todo!()
    }

    /// Returns the persisted weak identity path of `device_name`.
    pub fn get_identity_path(&self, device_name: &str) -> PathBuf {
        let _ = (self, device_name, PROXY_IDENTITY_FILE_SUFFIX);
        todo!()
    }

    /// Reads the stored collect token of `device_name`, or `None` when missing.
    pub fn load_collect_token(&self, device_name: &str) -> Result<Option<String>, ProxyStateError> {
        let _ = (self, device_name);
        todo!()
    }

    /// Atomically writes the collect token of `device_name` with mode `0600`.
    pub fn store_collect_token(
        &self,
        device_name: &str,
        token: &str,
    ) -> Result<(), ProxyStateError> {
        let _ = (self, device_name, token);
        todo!()
    }

    /// Loads or creates the persistent weak identity of `device_name` with
    /// mode `0600`.
    pub fn load_or_create_weak_identity(
        &self,
        device_name: &str,
    ) -> Result<String, ProxyStateError> {
        let _ = (self, device_name, WEAK_IDENTITY_BYTES);
        todo!()
    }
}

/// Resolves the reporter ID, weakness flag and subject identity keys for one
/// probed device.
pub fn derive_proxy_reporter_identity(
    observation: &ProbeObservation,
    state: &ProxyState,
    device_name: &str,
) -> Result<ProxyReporterIdentity, ProxyStateError> {
    let _ = (observation, state, device_name);
    todo!()
}

/// Builds the proxy report of `device` from its resolved identity.
pub fn build_proxy_report(
    device: &InventoryDevice,
    identity: &ProxyReporterIdentity,
    instance_id: Uuid,
    sent_at: Timestamp,
) -> Report {
    let _ = (
        device,
        identity,
        instance_id,
        sent_at,
        DEFAULT_INVENTORY_TTL_SECONDS,
        PROXY_REPORT_SEQUENCE,
        PROXY_TRANSPORT_METADATA_KEY,
        TRANSPORT_NAME_ADB,
        TRANSPORT_NAME_SSH,
    );
    todo!()
}

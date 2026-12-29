//! Proxy reporter identity, per-device state and report building.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use otti_api::constant::REPORT_FORMAT;
use otti_api::{
    IdentityKey, Report, ReportedNode, Timestamp, derive_node_identity, normalize_mac_address,
};
use otti_shared::constant::WEAK_IDENTITY_BYTES;
use otti_shared::generate_lowercase_hex;
use otti_shared::identity::{
    IdentityError, is_valid_persisted_identity, load_or_create_weak_identity, load_weak_identity,
};
use otti_shared::private_file::{
    PrivateDirectoryPolicy, TokenFileError, ensure_private_directory, read_token_file,
    write_private_file,
};
use uuid::Uuid;

use crate::constant::{
    PROXY_DIRECTORY_NAME, PROXY_IDENTITY_FILE_SUFFIX, PROXY_REPORT_SEQUENCE,
    PROXY_REPORTER_FILE_SUFFIX, PROXY_TOKEN_FILE_SUFFIX, PROXY_TRANSPORT_METADATA_KEY,
    SINGLE_NODE_LIVENESS, TRANSPORT_NAME_ADB, TRANSPORT_NAME_PING, TRANSPORT_NAME_SSH,
    TRANSPORT_NAME_TCP,
};
use crate::inventory::{InventoryDevice, TransportConfig, is_valid_device_name};
use crate::probe::{ProbeObservation, parse_machine_id, parse_serial};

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
    /// A stored reporter identity file is empty or invalid.
    #[error("reporter identity file {path} is invalid")]
    InvalidReporter {
        /// Path of the invalid reporter identity file.
        path: PathBuf,
    },
    /// A device name cannot be used as a state file name.
    #[error("invalid proxy device name {name:?}")]
    InvalidDeviceName {
        /// The rejected device name.
        name: String,
    },
    /// The operating system random source failed.
    #[error("random source failed: {0}")]
    Random(#[from] getrandom::Error),
}

impl ProxyState {
    /// Opens the proxy state under `state_dir`, creating private directories as
    /// needed.
    pub fn open(state_dir: &Path) -> Result<Self, ProxyStateError> {
        ensure_private_directory(state_dir, PrivateDirectoryPolicy::CreateOnly).map_err(
            |source| ProxyStateError::Io {
                path: state_dir.to_path_buf(),
                source,
            },
        )?;
        let proxy_directory = state_dir.join(PROXY_DIRECTORY_NAME);
        ensure_private_directory(&proxy_directory, PrivateDirectoryPolicy::EnforceNoLink).map_err(
            |source| ProxyStateError::Io {
                path: proxy_directory,
                source,
            },
        )?;
        Ok(Self {
            state_dir: state_dir.to_path_buf(),
        })
    }

    /// Returns the CLI state directory path.
    pub fn get_state_directory(&self) -> &Path {
        &self.state_dir
    }

    /// Returns the proxy directory path under the CLI state directory.
    pub fn get_proxy_directory(&self) -> PathBuf {
        self.state_dir.join(PROXY_DIRECTORY_NAME)
    }

    /// Returns the collect token path of `device_name`.
    pub fn get_token_path(&self, device_name: &str) -> PathBuf {
        self.get_proxy_directory()
            .join(build_device_file_name(device_name, PROXY_TOKEN_FILE_SUFFIX))
    }

    /// Returns the persisted weak identity path of `device_name`.
    pub fn get_identity_path(&self, device_name: &str) -> PathBuf {
        self.get_proxy_directory().join(build_device_file_name(
            device_name,
            PROXY_IDENTITY_FILE_SUFFIX,
        ))
    }

    /// Returns the enrolled reporter identity path of `device_name`.
    pub fn get_reporter_path(&self, device_name: &str) -> PathBuf {
        self.get_proxy_directory().join(build_device_file_name(
            device_name,
            PROXY_REPORTER_FILE_SUFFIX,
        ))
    }

    /// Reads the stored collect token of `device_name`, or `None` when missing.
    pub fn load_collect_token(&self, device_name: &str) -> Result<Option<String>, ProxyStateError> {
        validate_device_name(device_name)?;
        let path = self.get_token_path(device_name);
        read_optional_proxy_file(&path, |path| ProxyStateError::InvalidCollectToken { path })
    }

    /// Atomically writes the collect token of `device_name` with mode `0600`.
    pub fn store_collect_token(
        &self,
        device_name: &str,
        token: &str,
    ) -> Result<(), ProxyStateError> {
        validate_device_name(device_name)?;
        let path = self.get_token_path(device_name);
        let trimmed_token = token.trim();
        if trimmed_token.is_empty() {
            return Err(ProxyStateError::InvalidCollectToken { path });
        }
        self.ensure_proxy_directory()?;
        write_private_file(&path, trimmed_token)
            .map_err(|source| ProxyStateError::Io { path, source })
    }

    /// Reads the stored reporter identity of `device_name`, or `None` when missing.
    pub fn load_reporter_id(&self, device_name: &str) -> Result<Option<String>, ProxyStateError> {
        validate_device_name(device_name)?;
        let path = self.get_reporter_path(device_name);
        let Some(reporter_id) =
            read_optional_proxy_file(&path, |path| ProxyStateError::InvalidReporter { path })?
        else {
            return Ok(None);
        };
        if !is_valid_persisted_identity(&reporter_id) {
            return Err(ProxyStateError::InvalidReporter { path });
        }
        Ok(Some(reporter_id))
    }

    /// Atomically writes the enrolled reporter identity of `device_name` with
    /// mode `0600`.
    pub fn store_reporter_id(
        &self,
        device_name: &str,
        reporter_id: &str,
    ) -> Result<(), ProxyStateError> {
        validate_device_name(device_name)?;
        let path = self.get_reporter_path(device_name);
        if !is_valid_persisted_identity(reporter_id) {
            return Err(ProxyStateError::InvalidReporter { path });
        }
        self.ensure_proxy_directory()?;
        write_private_file(&path, reporter_id)
            .map_err(|source| ProxyStateError::Io { path, source })
    }

    /// Reads the existing persisted weak identity of `device_name`, if any,
    /// without creating one.
    pub fn load_existing_weak_identity(
        &self,
        device_name: &str,
    ) -> Result<Option<String>, ProxyStateError> {
        validate_device_name(device_name)?;
        let path = self.get_identity_path(device_name);
        load_weak_identity(&path).map_err(map_identity_error)
    }

    /// Loads the persisted weak identity or generates a new unsaved identity
    /// for `device_name`.
    pub(crate) fn load_or_generate_weak_identity(
        &self,
        device_name: &str,
    ) -> Result<String, ProxyStateError> {
        match self.load_existing_weak_identity(device_name)? {
            Some(identity) => Ok(identity),
            None => Ok(generate_lowercase_hex(WEAK_IDENTITY_BYTES)?),
        }
    }

    /// Loads or creates the persistent weak identity of `device_name` with
    /// mode `0600`.
    pub fn load_or_create_weak_identity(
        &self,
        device_name: &str,
    ) -> Result<String, ProxyStateError> {
        validate_device_name(device_name)?;
        let path = self.get_identity_path(device_name);
        load_or_create_weak_identity(&path, PrivateDirectoryPolicy::EnforceNoLink)
            .map_err(map_identity_error)
    }

    /// Writes a weak identity of `device_name` with mode `0600`.
    pub(crate) fn store_weak_identity(
        &self,
        device_name: &str,
        identity: &str,
    ) -> Result<(), ProxyStateError> {
        validate_device_name(device_name)?;
        let path = self.get_identity_path(device_name);
        self.ensure_proxy_directory()?;
        write_private_file(&path, identity).map_err(|source| ProxyStateError::Io { path, source })
    }

    fn ensure_proxy_directory(&self) -> Result<(), ProxyStateError> {
        let proxy_directory = self.get_proxy_directory();
        ensure_private_directory(&proxy_directory, PrivateDirectoryPolicy::EnforceNoLink).map_err(
            |source| ProxyStateError::Io {
                path: proxy_directory,
                source,
            },
        )
    }
}

fn read_optional_proxy_file(
    path: &Path,
    invalid_file: fn(PathBuf) -> ProxyStateError,
) -> Result<Option<String>, ProxyStateError> {
    let error = match read_token_file(path) {
        Ok(contents) => return Ok(Some(contents)),
        Err(TokenFileError::Io { source, .. }) if source.kind() == io::ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(error) => error,
    };
    match error {
        TokenFileError::Io { source, .. } if source.kind() == io::ErrorKind::InvalidData => {
            Err(invalid_file(path.to_path_buf()))
        }
        TokenFileError::Io { path, source } => Err(ProxyStateError::Io { path, source }),
        TokenFileError::Empty { path } | TokenFileError::ContainsWhitespace { path } => {
            Err(invalid_file(path))
        }
    }
}

fn map_identity_error(error: IdentityError) -> ProxyStateError {
    match error {
        IdentityError::InvalidPersistedIdentity { path } => {
            ProxyStateError::InvalidIdentity { path }
        }
        IdentityError::Io { path, source } => ProxyStateError::Io { path, source },
        IdentityError::Random(error) => ProxyStateError::Random(error),
    }
}

/// Resolves the reporter ID, weakness flag and subject identity keys for one
/// probed device.
pub fn derive_proxy_reporter_identity(
    observation: &ProbeObservation,
    state: &ProxyState,
    device_name: &str,
) -> Result<ProxyReporterIdentity, ProxyStateError> {
    resolve_proxy_reporter_identity(observation, || {
        state.load_or_create_weak_identity(device_name)
    })
}

/// Resolves the reporter identity for a probe, using a weak identity only
/// when no strong identity source is available.
pub(crate) fn resolve_proxy_reporter_identity(
    observation: &ProbeObservation,
    weak_reporter_id: impl FnOnce() -> Result<String, ProxyStateError>,
) -> Result<ProxyReporterIdentity, ProxyStateError> {
    let (reporter_id, identity_weak) = match derive_strong_reporter_id(observation) {
        Some(reporter_id) => (reporter_id, false),
        None => (weak_reporter_id()?, true),
    };
    Ok(ProxyReporterIdentity {
        reporter_id,
        identity_weak,
        identity_keys: collect_identity_keys(observation),
    })
}

/// Builds the proxy report of `device` from its resolved identity.
pub fn build_proxy_report(
    device: &InventoryDevice,
    identity: &ProxyReporterIdentity,
    instance_id: Uuid,
    sent_at: Timestamp,
) -> Report {
    let mut metadata = BTreeMap::new();
    metadata.extend(otti_api::convert_declared_metadata(&device.metadata));
    metadata.insert(
        PROXY_TRANSPORT_METADATA_KEY.to_owned(),
        serde_json::Value::String(get_transport_name(&device.transport).to_owned()),
    );
    Report {
        format: REPORT_FORMAT,
        instance_id,
        sequence: PROXY_REPORT_SEQUENCE,
        sent_at,
        ttl_seconds: Some(device.ttl_seconds),
        identity_weak: identity.identity_weak,
        subject: ReportedNode {
            key: device.name.clone(),
            kind: device.kind.clone(),
            name: device.name.clone(),
            group: None,
            liveness: SINGLE_NODE_LIVENESS,
            identity_keys: identity.identity_keys.clone(),
            starts_after: Vec::new(),
            labels: device.labels.clone(),
            metadata,
        },
        children: Vec::new(),
    }
}

fn build_device_file_name(device_name: &str, suffix: &str) -> String {
    let mut file_name = device_name.to_owned();
    file_name.push_str(suffix);
    file_name
}

fn validate_device_name(device_name: &str) -> Result<(), ProxyStateError> {
    if !is_valid_device_name(device_name) {
        return Err(ProxyStateError::InvalidDeviceName {
            name: device_name.to_owned(),
        });
    }
    Ok(())
}

fn derive_strong_reporter_id(observation: &ProbeObservation) -> Option<String> {
    derive_reporter_from_machine_id(observation.machine_id.as_deref())
        .or_else(|| derive_reporter_from_serial(observation.serial.as_deref()))
}

fn derive_reporter_from_machine_id(machine_id: Option<&str>) -> Option<String> {
    let machine_id = parse_machine_id(machine_id?)?;
    derive_node_identity(machine_id.as_bytes()).ok()
}

fn derive_reporter_from_serial(serial: Option<&str>) -> Option<String> {
    let serial = parse_serial(serial?)?;
    derive_node_identity(serial.as_bytes()).ok()
}

fn collect_identity_keys(observation: &ProbeObservation) -> Vec<IdentityKey> {
    let mut keys = BTreeSet::new();
    if let Some(product_uuid) = observation.product_uuid {
        keys.insert(IdentityKey::SmbiosUuid(product_uuid));
    }
    if let Some(serial) = observation.serial.as_deref().and_then(parse_serial) {
        keys.insert(IdentityKey::Serial(serial));
    }
    for mac_address in &observation.mac_addresses {
        if let Some(normalized) = normalize_mac_address(mac_address) {
            keys.insert(IdentityKey::MacAddress(normalized));
        }
    }
    keys.into_iter().collect()
}

fn get_transport_name(transport: &TransportConfig) -> &'static str {
    match transport {
        TransportConfig::Ssh { .. } => TRANSPORT_NAME_SSH,
        TransportConfig::Adb { .. } => TRANSPORT_NAME_ADB,
        TransportConfig::Ping { .. } => TRANSPORT_NAME_PING,
        TransportConfig::Tcp { .. } => TRANSPORT_NAME_TCP,
    }
}

//! Proxy reporter identity, per-device state and report building.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use otti_api::constant::{NODE_IDENTITY_HEX_LENGTH, REPORT_FORMAT};
use otti_api::{
    IdentityKey, Report, ReportedNode, Timestamp, derive_node_identity, normalize_mac_address,
};
use rustix::fs::{FileType, Mode, OFlags, Stat, fstat, open};
use rustix::io::Errno;
use uuid::Uuid;

use crate::constant::{
    LOWERCASE_HEX_FIRST_BYTE, LOWERCASE_HEX_LAST_BYTE, PERMISSION_BITS_MASK,
    PRIVATE_DIRECTORY_MODE, PRIVATE_FILE_INVALID_MESSAGE, PRIVATE_FILE_MODE, PROXY_DIRECTORY_NAME,
    PROXY_DIRECTORY_SYMLINK_MESSAGE, PROXY_IDENTITY_FILE_SUFFIX, PROXY_REPORT_SEQUENCE,
    PROXY_TOKEN_FILE_SUFFIX, PROXY_TRANSPORT_METADATA_KEY, SINGLE_NODE_LIVENESS,
    STATE_FILE_NAME_MISSING_MESSAGE, STATE_FILE_TEMP_RANDOM_BYTES, STATE_FILE_TEMP_SUFFIX,
    STATE_PATH_NOT_DIRECTORY_MESSAGE, TRANSPORT_NAME_ADB, TRANSPORT_NAME_SSH, WEAK_IDENTITY_BYTES,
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
        ensure_state_directory(state_dir).map_err(|source| ProxyStateError::Io {
            path: state_dir.to_path_buf(),
            source,
        })?;
        let proxy_directory = state_dir.join(PROXY_DIRECTORY_NAME);
        ensure_proxy_directory(&proxy_directory).map_err(|source| ProxyStateError::Io {
            path: proxy_directory,
            source,
        })?;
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

    /// Reads the stored collect token of `device_name`, or `None` when missing.
    pub fn load_collect_token(&self, device_name: &str) -> Result<Option<String>, ProxyStateError> {
        validate_device_name(device_name)?;
        let path = self.get_token_path(device_name);
        let contents = match read_private_file(&path) {
            Ok(contents) => contents,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) if source.kind() == io::ErrorKind::InvalidData => {
                return Err(ProxyStateError::InvalidCollectToken { path });
            }
            Err(source) => return Err(ProxyStateError::Io { path, source }),
        };
        let token = contents.trim();
        if token.is_empty() {
            return Err(ProxyStateError::InvalidCollectToken { path });
        }
        Ok(Some(token.to_owned()))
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

    /// Loads or creates the persistent weak identity of `device_name` with
    /// mode `0600`.
    pub fn load_or_create_weak_identity(
        &self,
        device_name: &str,
    ) -> Result<String, ProxyStateError> {
        validate_device_name(device_name)?;
        let path = self.get_identity_path(device_name);
        match read_private_file(&path) {
            Ok(contents) => {
                let value = contents.trim();
                if !is_valid_persisted_identity(value) {
                    return Err(ProxyStateError::InvalidIdentity { path });
                }
                Ok(value.to_owned())
            }
            Err(source) if source.kind() == io::ErrorKind::NotFound => {
                self.create_weak_identity(&path)
            }
            Err(source) if source.kind() == io::ErrorKind::InvalidData => {
                Err(ProxyStateError::InvalidIdentity { path })
            }
            Err(source) => Err(ProxyStateError::Io { path, source }),
        }
    }

    fn create_weak_identity(&self, path: &Path) -> Result<String, ProxyStateError> {
        self.ensure_proxy_directory()?;
        let mut bytes = [0_u8; WEAK_IDENTITY_BYTES];
        getrandom::fill(&mut bytes)?;
        let reporter_id = base16ct::lower::encode_string(&bytes);
        write_private_file(path, &reporter_id).map_err(|source| ProxyStateError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(reporter_id)
    }

    fn ensure_proxy_directory(&self) -> Result<(), ProxyStateError> {
        let proxy_directory = self.get_proxy_directory();
        ensure_proxy_directory(&proxy_directory).map_err(|source| ProxyStateError::Io {
            path: proxy_directory,
            source,
        })
    }
}

/// Reads a private regular file through one descriptor, rejecting symlinks,
/// non-regular files and loose permissions; `ELOOP` and `EMLINK` count as
/// rejected symlinks.
pub fn read_private_file(path: &Path) -> io::Result<String> {
    let open_flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let fd = match open(path, open_flags, Mode::empty()) {
        Ok(fd) => fd,
        Err(error) if is_symlink_open_error(error) => {
            return Err(invalid_private_file_error());
        }
        Err(error) => return Err(error.into()),
    };
    let stat = fstat(&fd)?;
    verify_private_regular_file(&stat)?;
    let mut file = File::from(fd);
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

fn is_symlink_open_error(error: Errno) -> bool {
    error == Errno::LOOP || error == Errno::MLINK
}

fn invalid_private_file_error() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, PRIVATE_FILE_INVALID_MESSAGE)
}

fn verify_private_regular_file(stat: &Stat) -> io::Result<()> {
    let file_type = FileType::from_raw_mode(stat.st_mode);
    let mode = Mode::from_raw_mode(stat.st_mode);
    let extra_permission_bits =
        u64::from(mode.bits()) & u64::from(PERMISSION_BITS_MASK) & !u64::from(PRIVATE_FILE_MODE);
    if file_type == FileType::RegularFile && extra_permission_bits == 0 {
        return Ok(());
    }
    Err(invalid_private_file_error())
}

/// Resolves the reporter ID, weakness flag and subject identity keys for one
/// probed device.
pub fn derive_proxy_reporter_identity(
    observation: &ProbeObservation,
    state: &ProxyState,
    device_name: &str,
) -> Result<ProxyReporterIdentity, ProxyStateError> {
    let strong_reporter_id = derive_strong_reporter_id(observation);
    let (reporter_id, identity_weak) = match strong_reporter_id {
        Some(reporter_id) => (reporter_id, false),
        None => (state.load_or_create_weak_identity(device_name)?, true),
    };
    Ok(ProxyReporterIdentity {
        reporter_id,
        identity_weak,
        identity_keys: collect_identity_keys(observation),
    })
}

/// Builds the declared metadata a proxy report carries from device metadata.
pub fn build_declared_device_metadata(
    declared: &BTreeMap<String, String>,
) -> BTreeMap<String, serde_json::Value> {
    otti_api::metadata::convert_declared_metadata(declared)
}

/// Builds the proxy report of `device` from its resolved identity.
pub fn build_proxy_report(
    device: &InventoryDevice,
    identity: &ProxyReporterIdentity,
    instance_id: Uuid,
    sent_at: Timestamp,
) -> Report {
    let mut metadata = BTreeMap::new();
    if !device.metadata.is_empty() {
        metadata.extend(build_declared_device_metadata(&device.metadata));
    }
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

fn ensure_state_directory(path: &Path) -> io::Result<()> {
    match fs::metadata(path) {
        Ok(metadata) => verify_directory(metadata),
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new()
                .recursive(true)
                .mode(PRIVATE_DIRECTORY_MODE)
                .create(path)?;
            verify_directory(fs::metadata(path)?)?;
            fs::set_permissions(path, fs::Permissions::from_mode(PRIVATE_DIRECTORY_MODE))
        }
        Err(source) => Err(source),
    }
}

fn ensure_proxy_directory(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    PROXY_DIRECTORY_SYMLINK_MESSAGE,
                ));
            }
            verify_directory(metadata)?;
            fs::set_permissions(path, fs::Permissions::from_mode(PRIVATE_DIRECTORY_MODE))
        }
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new()
                .mode(PRIVATE_DIRECTORY_MODE)
                .create(path)?;
            fs::set_permissions(path, fs::Permissions::from_mode(PRIVATE_DIRECTORY_MODE))
        }
        Err(source) => Err(source),
    }
}

fn verify_directory(metadata: fs::Metadata) -> io::Result<()> {
    if metadata.is_dir() {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::NotADirectory,
        STATE_PATH_NOT_DIRECTORY_MESSAGE,
    ))
}

fn write_private_file(path: &Path, contents: &str) -> io::Result<()> {
    let Some(file_name) = path.file_name() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            STATE_FILE_NAME_MISSING_MESSAGE,
        ));
    };
    let temp_name = build_temp_file_name(file_name)?;
    let temp_path = path.with_file_name(temp_name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(PRIVATE_FILE_MODE)
        .open(&temp_path)?;
    let write_result = write_private_temp_file(&mut file, contents);
    drop(file);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }
    if let Err(error) = fs::rename(&temp_path, path) {
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }
    sync_parent_directory(path)
}

fn build_temp_file_name(file_name: &std::ffi::OsStr) -> io::Result<std::ffi::OsString> {
    let mut bytes = [0_u8; STATE_FILE_TEMP_RANDOM_BYTES];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    let random_suffix = base16ct::lower::encode_string(&bytes);
    let mut temp_name = file_name.to_os_string();
    temp_name.push(STATE_FILE_TEMP_SUFFIX);
    temp_name.push(random_suffix);
    Ok(temp_name)
}

fn write_private_temp_file(file: &mut File, contents: &str) -> io::Result<()> {
    file.set_permissions(fs::Permissions::from_mode(PRIVATE_FILE_MODE))?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()
}

fn sync_parent_directory(path: &Path) -> io::Result<()> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    if parent.as_os_str().is_empty() {
        return Ok(());
    }
    File::open(parent)?.sync_all()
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

fn is_lowercase_hex_byte(byte: u8) -> bool {
    byte.is_ascii_digit() || (LOWERCASE_HEX_FIRST_BYTE..=LOWERCASE_HEX_LAST_BYTE).contains(&byte)
}

fn is_valid_persisted_identity(value: &str) -> bool {
    value.len() == NODE_IDENTITY_HEX_LENGTH && value.bytes().all(is_lowercase_hex_byte)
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
    }
}

//! VMware Fusion VM collection through `vmrun` and `.vmx` files.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use otti_api::constant::{ALL_F_UUID, NIL_UUID, NODE_KIND_VM};
use otti_api::{CollectError, Collector, IdentityKey, Liveness, ObservedNode};
use uuid::Uuid;

use crate::constant::{
    SINGLE_NODE_LIVENESS, SMBIOS_WIRE_UUID_BYTE_SEPARATOR, SMBIOS_WIRE_UUID_BYTES,
    SMBIOS_WIRE_UUID_HEX_RADIX, SMBIOS_WIRE_UUID_TOKEN_LENGTH, VM_KEY_PREFIX,
    VMRUN_EXIT_ERROR_PREFIX, VMRUN_FUSION_LIST_ARGUMENTS, VMRUN_LIST_COUNT_ERROR,
    VMRUN_LIST_COUNT_MISMATCH_ERROR, VMRUN_LIST_HEADER_ERROR, VMRUN_LIST_HEADER_PREFIX,
    VMRUN_LIST_PATH_ERROR, VMRUN_OUTPUT_ENCODING_ERROR_PREFIX, VMRUN_SPAWN_ERROR_PREFIX,
    VMX_ADDRESS_KEY_SUFFIX, VMX_COMMENT_PREFIX, VMX_DISPLAY_NAME_KEY, VMX_ETHERNET_KEY_PREFIX,
    VMX_FILE_EXTENSION, VMX_FILE_READ_ERROR_PREFIX, VMX_GENERATED_ADDRESS_KEY_SUFFIX,
    VMX_KEY_VALUE_SEPARATOR, VMX_UUID_BIOS_KEY, VMX_VALUE_QUOTE,
};
use crate::identity::build_identity_keys;

/// Runs a `vmrun` command and returns its standard output.
pub trait VmrunRunner: Send + Sync {
    /// Runs `program` with `arguments`, returning its standard output on success.
    fn run_command(&self, program: &Path, arguments: &[&str]) -> Result<String, CollectError>;
}

/// Runs `vmrun` as a child process, reporting spawn or exit failures as
/// [`CollectError::Unavailable`].
#[derive(Debug, Default)]
pub struct SystemVmrunRunner;

impl VmrunRunner for SystemVmrunRunner {
    fn run_command(&self, program: &Path, arguments: &[&str]) -> Result<String, CollectError> {
        let output = Command::new(program)
            .args(arguments)
            .output()
            .map_err(|source| {
                CollectError::Unavailable(format!("{VMRUN_SPAWN_ERROR_PREFIX}{source}"))
            })?;
        if !output.status.success() {
            return Err(CollectError::Unavailable(format!(
                "{VMRUN_EXIT_ERROR_PREFIX}{}",
                output.status
            )));
        }
        String::from_utf8(output.stdout).map_err(|source| {
            CollectError::Unreadable(format!("{VMRUN_OUTPUT_ENCODING_ERROR_PREFIX}{source}"))
        })
    }
}

/// One running VMware Fusion VM observed from its `.vmx` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FusionVmNode {
    /// Display name of the VM, or the `.vmx` file stem when the config has none.
    pub name: String,
    /// Valid SMBIOS system UUID followed by normalized NIC MAC addresses.
    pub identity_keys: Vec<IdentityKey>,
}

impl ObservedNode for FusionVmNode {
    fn get_key(&self) -> String {
        format!("{VM_KEY_PREFIX}{}", self.name)
    }

    fn get_kind(&self) -> &str {
        NODE_KIND_VM
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn get_liveness(&self) -> Liveness {
        SINGLE_NODE_LIVENESS
    }

    fn get_labels(&self) -> BTreeMap<String, String> {
        BTreeMap::new()
    }

    fn get_identity_keys(&self) -> Vec<IdentityKey> {
        self.identity_keys.clone()
    }
}

/// Collects running VMware Fusion VMs through `vmrun` and their `.vmx` files.
pub struct FusionCollector {
    vmrun_path: PathBuf,
    runner: Arc<dyn VmrunRunner>,
}

impl FusionCollector {
    /// Builds a collector that runs `vmrun_path` as a child process.
    pub fn new(vmrun_path: PathBuf) -> Self {
        Self::with_runner(vmrun_path, Arc::new(SystemVmrunRunner))
    }

    /// Builds a collector with an injected `vmrun` runner.
    pub fn with_runner(vmrun_path: PathBuf, runner: Arc<dyn VmrunRunner>) -> Self {
        Self { vmrun_path, runner }
    }
}

impl Collector for FusionCollector {
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError> {
        let output = self
            .runner
            .run_command(&self.vmrun_path, &VMRUN_FUSION_LIST_ARGUMENTS)?;
        let vmx_paths = parse_vmrun_list_output(&output)?;
        let mut nodes: Vec<Box<dyn ObservedNode>> = Vec::new();
        for vmx_path in &vmx_paths {
            let node = parse_vmx_file(vmx_path)?;
            nodes.push(Box::new(node));
        }
        nodes.sort_by_key(|node| node.get_key());
        Ok(nodes)
    }
}

/// Parses `vmrun -T fusion list` output into the listed running VM `.vmx`
/// paths, rejecting missing, malformed or count-mismatched output as
/// unreadable.
pub fn parse_vmrun_list_output(output: &str) -> Result<Vec<PathBuf>, CollectError> {
    let mut lines = output.lines();
    let header = lines
        .next()
        .ok_or_else(|| CollectError::Unreadable(VMRUN_LIST_HEADER_ERROR.to_owned()))?;
    let count_text = header
        .trim()
        .strip_prefix(VMRUN_LIST_HEADER_PREFIX)
        .ok_or_else(|| CollectError::Unreadable(VMRUN_LIST_HEADER_ERROR.to_owned()))?
        .trim();
    let count: usize = count_text
        .parse()
        .map_err(|_| CollectError::Unreadable(VMRUN_LIST_COUNT_ERROR.to_owned()))?;
    let mut paths = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let path = PathBuf::from(trimmed);
        if path.extension().and_then(|extension| extension.to_str()) != Some(VMX_FILE_EXTENSION) {
            return Err(CollectError::Unreadable(VMRUN_LIST_PATH_ERROR.to_owned()));
        }
        paths.push(path);
    }
    if paths.len() != count {
        return Err(CollectError::Unreadable(
            VMRUN_LIST_COUNT_MISMATCH_ERROR.to_owned(),
        ));
    }
    Ok(paths)
}

/// Parses a raw 16-byte SMBIOS wire-order `uuid.bios` value into its canonical
/// UUID, rejecting malformed, nil and all-ones values.
pub fn parse_smbios_wire_uuid(raw: &str) -> Option<Uuid> {
    let mut bytes = Vec::with_capacity(SMBIOS_WIRE_UUID_BYTES);
    for token in raw.split(|character: char| {
        character.is_whitespace() || character == SMBIOS_WIRE_UUID_BYTE_SEPARATOR
    }) {
        if token.is_empty() {
            continue;
        }
        if token.len() != SMBIOS_WIRE_UUID_TOKEN_LENGTH
            || !token.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return None;
        }
        let byte = u8::from_str_radix(token, SMBIOS_WIRE_UUID_HEX_RADIX).ok()?;
        bytes.push(byte);
    }
    if bytes.len() != SMBIOS_WIRE_UUID_BYTES {
        return None;
    }
    let raw_bytes: [u8; SMBIOS_WIRE_UUID_BYTES] = bytes.try_into().ok()?;
    let uuid = Uuid::from_bytes_le(raw_bytes);
    if uuid == NIL_UUID || uuid == ALL_F_UUID {
        return None;
    }
    Some(uuid)
}

/// Parses `.vmx` settings into a VM node, falling back to the `.vmx` file stem
/// for the name when `displayName` is absent, preferring `ethernet<N>.address`
/// over `ethernet<N>.generatedAddress` for each NIC, and skipping a missing or
/// invalid `uuid.bios`.
pub fn parse_vmx_node(contents: &str, vmx_path: &Path) -> FusionVmNode {
    let mut display_name: Option<String> = None;
    let mut smbios_uuid: Option<Uuid> = None;
    let mut assigned_addresses: BTreeMap<u32, String> = BTreeMap::new();
    let mut generated_addresses: BTreeMap<u32, String> = BTreeMap::new();
    for line in contents.lines() {
        let Some((key, value)) = parse_vmx_setting(line) else {
            continue;
        };
        if key == VMX_DISPLAY_NAME_KEY {
            if !value.is_empty() {
                display_name = Some(value.to_owned());
            }
            continue;
        }
        if key == VMX_UUID_BIOS_KEY {
            smbios_uuid = parse_smbios_wire_uuid(value);
            continue;
        }
        if let Some(index) = parse_ethernet_index(key, VMX_ADDRESS_KEY_SUFFIX) {
            assigned_addresses.insert(index, value.to_owned());
            continue;
        }
        if let Some(index) = parse_ethernet_index(key, VMX_GENERATED_ADDRESS_KEY_SUFFIX) {
            generated_addresses.insert(index, value.to_owned());
        }
    }
    let name = display_name.unwrap_or_else(|| get_vmx_file_stem(vmx_path));
    let mut nic_indices = BTreeSet::new();
    nic_indices.extend(assigned_addresses.keys().copied());
    nic_indices.extend(generated_addresses.keys().copied());
    let mac_addresses: Vec<String> = nic_indices
        .into_iter()
        .filter_map(|index| {
            assigned_addresses
                .get(&index)
                .or_else(|| generated_addresses.get(&index))
                .cloned()
        })
        .collect();
    let identity_keys =
        build_identity_keys(smbios_uuid.map(IdentityKey::SmbiosUuid), &mac_addresses);
    FusionVmNode {
        name,
        identity_keys,
    }
}

/// Reads and parses a `.vmx` file into a VM node, reporting an unreadable file
/// as [`CollectError::Unreadable`].
pub fn parse_vmx_file(vmx_path: &Path) -> Result<FusionVmNode, CollectError> {
    let contents = std::fs::read_to_string(vmx_path).map_err(|source| {
        CollectError::Unreadable(format!(
            "{VMX_FILE_READ_ERROR_PREFIX}{}: {source}",
            vmx_path.display()
        ))
    })?;
    Ok(parse_vmx_node(&contents, vmx_path))
}

fn parse_vmx_setting(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with(VMX_COMMENT_PREFIX) {
        return None;
    }
    let (key, value) = trimmed.split_once(VMX_KEY_VALUE_SEPARATOR)?;
    let key = key.trim();
    if key.is_empty() {
        return None;
    }
    let value = value.trim().trim_matches(VMX_VALUE_QUOTE);
    Some((key, value))
}

fn parse_ethernet_index(key: &str, suffix: &str) -> Option<u32> {
    let middle = key
        .strip_prefix(VMX_ETHERNET_KEY_PREFIX)?
        .strip_suffix(suffix)?;
    if middle.is_empty() || !middle.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    middle.parse().ok()
}

fn get_vmx_file_stem(vmx_path: &Path) -> String {
    vmx_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .to_owned()
}

//! VMware Fusion VM collection through `vmrun` and `.vmx` files.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use otti_api::{CollectError, Collector, IdentityKey, Liveness, ObservedNode};
use uuid::Uuid;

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
        let _ = (program, arguments);
        todo!()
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
        todo!()
    }

    fn get_kind(&self) -> &str {
        todo!()
    }

    fn get_name(&self) -> &str {
        todo!()
    }

    fn get_liveness(&self) -> Liveness {
        todo!()
    }

    fn get_labels(&self) -> BTreeMap<String, String> {
        todo!()
    }

    fn get_identity_keys(&self) -> Vec<IdentityKey> {
        todo!()
    }
}

/// Collects running VMware Fusion VMs through `vmrun` and their `.vmx` files.
#[allow(dead_code)]
pub struct FusionCollector {
    vmrun_path: PathBuf,
    runner: Arc<dyn VmrunRunner>,
}

impl FusionCollector {
    /// Builds a collector that runs `vmrun_path` as a child process.
    pub fn new(vmrun_path: PathBuf) -> Self {
        let _ = vmrun_path;
        todo!()
    }

    /// Builds a collector with an injected `vmrun` runner.
    pub fn with_runner(vmrun_path: PathBuf, runner: Arc<dyn VmrunRunner>) -> Self {
        let _ = (vmrun_path, runner);
        todo!()
    }
}

impl Collector for FusionCollector {
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError> {
        todo!()
    }
}

/// Parses `vmrun -T fusion list` output into the listed running VM `.vmx`
/// paths, rejecting missing, malformed or count-mismatched output as
/// unreadable.
pub fn parse_vmrun_list_output(output: &str) -> Result<Vec<PathBuf>, CollectError> {
    let _ = output;
    todo!()
}

/// Parses a raw 16-byte SMBIOS wire-order `uuid.bios` value into its canonical
/// UUID, rejecting malformed, nil and all-ones values.
pub fn parse_smbios_wire_uuid(raw: &str) -> Option<Uuid> {
    let _ = raw;
    todo!()
}

/// Parses `.vmx` settings into a VM node, falling back to the `.vmx` file stem
/// for the name when `displayName` is absent and skipping a missing or invalid
/// `uuid.bios`.
pub fn parse_vmx_node(contents: &str, vmx_path: &Path) -> FusionVmNode {
    let _ = (contents, vmx_path);
    todo!()
}

/// Reads and parses a `.vmx` file into a VM node, reporting an unreadable file
/// as [`CollectError::Unreadable`].
pub fn parse_vmx_file(vmx_path: &Path) -> Result<FusionVmNode, CollectError> {
    let _ = vmx_path;
    todo!()
}

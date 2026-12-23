//! Wire types of the Otti API, shared by the server and every client.
//!
//! This crate must not depend on `otti-core`; clients reach the core only
//! through the server.
//!
//! Every input type carries `#[serde(deny_unknown_fields)]`, enums with data
//! stay externally tagged because serde ignores that attribute on internally
//! tagged enums (serde#2123), and no input type uses `#[serde(flatten)]`, which
//! also defeats it. Response-only wrapper types may flatten an existing
//! response because response types omit `deny_unknown_fields`, so clients keep
//! reading them when the API adds fields within `/v1`.

pub mod app_directory;
mod change;
pub mod constant;
mod graph;
mod hash;
mod identity;
mod mac;
mod meta;
pub mod metadata;
mod node;
pub mod private_file;
mod problem;
mod read;
mod report;
pub mod server_url;
pub mod smbios;
mod timestamp;
mod token;
pub mod yaml;

pub use app_directory::{AppDirectories, get_app_directories};
pub use change::{
    BlastRadiusSource, Change, ChangeOpenRequest, ChangeOpenResponse, ChangeRenewRequest,
    ChangeState, ChangeTouch,
};
pub use constant::REPORT_FORMAT;
pub use etcetera::HomeDirError;
pub use graph::{
    Edge, EdgeKind, Graph, Impact, ImpactEntry, ImpactError, Node, NodeId, NodeState, PathStep,
    Severity, Violation,
};
pub use hash::{IdentityError, compute_snapshot_hash, derive_node_identity};
pub use identity::{ConflictResolveRequest, IdentityLinkRequest};
pub use mac::{is_broadcast_or_multicast_mac_address, normalize_mac_address};
pub use meta::Meta;
pub use metadata::{
    MetadataFilter, build_node_metadata, convert_declared_metadata, find_invalid_metadata_key,
    has_reserved_metadata_prefix, is_valid_metadata_key, merge_metadata,
};
pub use node::{CollectError, Collector, IdentityKey, Liveness, ObservedNode, ReportedNode};
pub use private_file::{PrivateDirectoryPolicy, ensure_private_directory, write_private_file};
pub use problem::Problem;
pub use read::{LabelCheckRequest, LabelCheckResponse, NodeLookup};
pub use report::{Heartbeat, HeartbeatReply, Leaving, Report, ReporterId};
pub use server_url::{ServerUrlError, parse_server_url};
pub use smbios::{build_smbios_uuid_variants, normalize_smbios_uuid};
pub use timestamp::Timestamp;
pub use token::{
    JoinRequest, JoinResponse, JoinTokenCreateRequest, TokenCreateRequest, TokenCreateResponse,
    TokenScope, TokenSummary,
};
pub use yaml::{
    YamlConfigError, YamlError, YamlSerializeError, parse_versioned_yaml, parse_yaml,
    serialize_yaml,
};

//! Wire types of the Otti API, shared by the server and every client.
//!
//! This crate must not depend on `otti-core`; clients reach the core only
//! through the server.
//!
//! Rules for every type here:
//! - inputs carry `#[serde(deny_unknown_fields)]`;
//! - enums with data are externally tagged (`{"vm": {..}}`), because serde
//!   ignores `deny_unknown_fields` on internally tagged enums (serde#2123);
//! - no `#[serde(flatten)]`, which also defeats `deny_unknown_fields`.

pub mod constant;
mod graph;
mod hash;
mod mac;
mod report;
mod timestamp;

pub use constant::REPORT_FORMAT;
pub use graph::{Edge, EdgeKind, Graph, Node, NodeId, NodeKind, NodeState, Severity, Violation};
pub use hash::{IdentityError, node_identity, snapshot_hash};
pub use mac::normalize_mac;
pub use report::{
    Child, ContainerChild, Heartbeat, HeartbeatReply, Leaving, NativeService, Report, ReporterId,
    Subject, SubjectKind, VmChild,
};
pub use timestamp::Timestamp;

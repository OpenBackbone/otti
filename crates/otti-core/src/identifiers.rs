//! Internal node IDs and public ID helpers.

use otti_api::constant::DEFAULT_GROUP;
use otti_api::{NodeId, ReporterId};

use crate::constant::{CHILD_KEY_SEPARATOR, ID_SEGMENT_SEPARATOR};

/// Internal node ID for `reporter`'s own node or one of its direct children.
pub fn build_node_id(reporter: &ReporterId, child_key: Option<&str>) -> NodeId {
    let mut id = reporter.0.clone();
    if let Some(child_key) = child_key {
        id.push_str(CHILD_KEY_SEPARATOR);
        id.push_str(child_key);
    }
    NodeId(id)
}

/// Public ID of a reporter's own node: the name its reporter gave it.
pub fn build_subject_public_id(name: &str) -> String {
    name.to_owned()
}

/// Public ID of a hosted node: `<host>/<group>/<name>`, with the default group
/// when the node has none of its own.
pub fn build_child_public_id(host_public_id: &str, group: Option<&str>, name: &str) -> String {
    [host_public_id, group.unwrap_or(DEFAULT_GROUP), name].join(ID_SEGMENT_SEPARATOR)
}

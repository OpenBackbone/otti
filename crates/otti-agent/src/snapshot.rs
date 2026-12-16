//! Snapshot builder that turns collectors into reports.

use otti_api::{Collector, ObservedNode, Report, ReportedNode, Timestamp};
use uuid::Uuid;

/// Builds reports from the subject node and configured collectors, keeping
/// each collector's last successful children on failure.
#[allow(dead_code)]
pub struct SnapshotBuilder {
    subject: Box<dyn ObservedNode>,
    identity_weak: bool,
    collectors: Vec<Box<dyn Collector>>,
    last_children: Vec<Option<Vec<ReportedNode>>>,
}

impl SnapshotBuilder {
    /// Builds a snapshot builder for `subject` and `collectors`.
    pub fn new(
        subject: Box<dyn ObservedNode>,
        identity_weak: bool,
        collectors: Vec<Box<dyn Collector>>,
    ) -> Self {
        let _ = (subject, identity_weak, collectors);
        todo!()
    }

    /// Builds a report from the subject and every collector.
    pub fn build_report(&mut self, instance_id: Uuid, sequence: u64, sent_at: Timestamp) -> Report {
        let _ = (instance_id, sequence, sent_at);
        todo!()
    }
}

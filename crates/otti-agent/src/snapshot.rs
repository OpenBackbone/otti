//! Snapshot builder that turns collectors into reports.

use otti_api::{Collector, ObservedNode, REPORT_FORMAT, Report, ReportedNode, Timestamp};
use uuid::Uuid;

use crate::constant::COLLECTOR_ERROR_LOG_PREFIX;

/// Builds reports from the subject node and configured collectors, keeping
/// each collector's last successful children on failure.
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
        let last_children = vec![None; collectors.len()];
        Self {
            subject,
            identity_weak,
            collectors,
            last_children,
        }
    }

    /// Builds a report from the subject and every collector.
    pub fn build_report(&mut self, instance_id: Uuid, sequence: u64, sent_at: Timestamp) -> Report {
        let subject = self.subject.build_reported_node();
        let mut children = Vec::new();
        for (index, collector) in self.collectors.iter().enumerate() {
            match collector.collect_nodes() {
                Ok(nodes) => {
                    let reported: Vec<ReportedNode> = nodes
                        .iter()
                        .map(|node| node.build_reported_node())
                        .collect();
                    self.last_children[index] = Some(reported.clone());
                    children.extend(reported);
                }
                Err(error) => {
                    eprintln!("{COLLECTOR_ERROR_LOG_PREFIX}{error}");
                    if let Some(last) = &self.last_children[index] {
                        children.extend(last.clone());
                    }
                }
            }
        }
        children.sort_by(|left, right| left.key.cmp(&right.key));
        Report {
            format: REPORT_FORMAT,
            instance_id,
            sequence,
            sent_at,
            ttl_seconds: None,
            identity_weak: self.identity_weak,
            subject,
            children,
        }
    }
}

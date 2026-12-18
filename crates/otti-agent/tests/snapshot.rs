//! Snapshot builder and collector failure policy.

mod common;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::build_test_self_node;
use common::constant::*;
use common::get_expected_platform;
use otti_agent::config::AgentKind;
use otti_agent::constant::{AGENT_CONFIG_FORMAT, AGENT_PLATFORM_METADATA_KEY};
use otti_agent::native_service::NativeServiceNode;
use otti_agent::self_node::SelfNode;
use otti_agent::snapshot::SnapshotBuilder;
use otti_api::{CollectError, Collector, ObservedNode, Report, Timestamp};
use time::OffsetDateTime;
use uuid::Uuid;

struct FailingCollector {
    calls: AtomicUsize,
}

impl FailingCollector {
    fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
        }
    }
}

impl Collector for FailingCollector {
    fn collect_nodes(&self) -> Result<Vec<Box<dyn ObservedNode>>, CollectError> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        if call == 0 {
            let node = NativeServiceNode {
                name: TEST_NATIVE_SERVICE_NAME.to_owned(),
                labels: BTreeMap::new(),
                metadata: BTreeMap::new(),
            };
            return Ok(vec![Box::new(node)]);
        }
        Err(CollectError::Unavailable(
            SYNTHETIC_COLLECTOR_FAILURE.to_owned(),
        ))
    }
}

fn build_snapshot_builder() -> SnapshotBuilder {
    let subject = SelfNode {
        name: TEST_AGENT_NAME.to_owned(),
        kind: AgentKind::Machine,
        labels: BTreeMap::new(),
        metadata: BTreeMap::new(),
        platform: get_expected_platform().to_owned(),
        identity_keys: Vec::new(),
    };
    SnapshotBuilder::new(
        Box::new(subject),
        false,
        vec![Box::new(FailingCollector::new())],
    )
}

#[test]
fn report_has_format_v1_no_ttl_and_subject_and_children() {
    let mut builder = build_snapshot_builder();
    let instance_id = Uuid::parse_str(TEST_INSTANCE_ID).expect("instance ID");
    let sent_at = Timestamp(OffsetDateTime::UNIX_EPOCH);
    let report: Report = builder.build_report(instance_id, 1, sent_at);
    assert_eq!(report.format, AGENT_CONFIG_FORMAT);
    assert_eq!(report.instance_id, instance_id);
    assert_eq!(report.sequence, 1);
    assert_eq!(report.sent_at, sent_at);
    assert!(report.ttl_seconds.is_none());
    assert!(!report.identity_weak);
    assert_eq!(report.subject.name, TEST_AGENT_NAME);
    assert_eq!(
        report
            .subject
            .metadata
            .get(AGENT_PLATFORM_METADATA_KEY)
            .and_then(serde_json::Value::as_str),
        Some(get_expected_platform())
    );
    assert_eq!(report.children.len(), 1);
    let expected_key = format!(
        "{}{}",
        otti_agent::constant::NATIVE_SERVICE_KEY_PREFIX,
        TEST_NATIVE_SERVICE_NAME
    );
    assert_eq!(report.children[0].key, expected_key);
}

#[test]
fn collector_failure_keeps_last_successful_children() {
    let mut builder = build_snapshot_builder();
    let instance_id = Uuid::parse_str(TEST_INSTANCE_ID).expect("instance ID");
    let sent_at = Timestamp(OffsetDateTime::UNIX_EPOCH);
    let first = builder.build_report(instance_id, 1, sent_at);
    assert_eq!(first.children.len(), 1);
    let second = builder.build_report(instance_id, 2, sent_at);
    assert_eq!(second.children, first.children);
    assert!(!second.children.is_empty());
}

#[test]
fn snapshot_builder_uses_fixture_subject() {
    let subject = build_test_self_node();
    assert_eq!(subject.get_name(), TEST_AGENT_NAME);
}

//! Collector builder wiring for configured host collectors.

mod common;

use common::build_test_agent_config;
use otti_agent::build_collectors;
use otti_agent::collectors::build_docker_event_watchers;
use otti_agent::config::CollectorConfig;

#[test]
fn build_collectors_includes_fusion_and_native_service_collectors() {
    let directory = tempfile::tempdir().expect("temp dir");
    let mut config = build_test_agent_config(directory.path().to_path_buf());
    config.collectors = vec![CollectorConfig::Fusion { vmrun_path: None }];
    let collectors = build_collectors(&config);
    assert_eq!(collectors.len(), 2);
}

#[test]
fn build_collectors_includes_configured_docker_and_fusion_collectors() {
    let directory = tempfile::tempdir().expect("temp dir");
    let mut config = build_test_agent_config(directory.path().to_path_buf());
    config.collectors = vec![
        CollectorConfig::Docker { socket: None },
        CollectorConfig::Fusion { vmrun_path: None },
    ];
    let collectors = build_collectors(&config);
    assert_eq!(collectors.len(), 3);
}

#[test]
fn build_docker_event_watchers_skips_fusion_collectors() {
    let directory = tempfile::tempdir().expect("temp dir");
    let mut config = build_test_agent_config(directory.path().to_path_buf());
    config.collectors = vec![
        CollectorConfig::Docker { socket: None },
        CollectorConfig::Fusion { vmrun_path: None },
        CollectorConfig::Docker { socket: None },
    ];
    let watchers = build_docker_event_watchers(&config);
    assert_eq!(watchers.len(), 2);
}

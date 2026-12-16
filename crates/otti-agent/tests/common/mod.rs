#![allow(dead_code)]

//! Helpers and fixtures shared by the integration tests.

pub mod constant;
pub mod fake_api;
pub mod server;

use std::collections::BTreeMap;
use std::path::PathBuf;

use otti_agent::SelfNode;
use otti_agent::config::{AgentConfig, AgentKind};
use otti_agent::constant as agent_constant;
use otti_agent::identity::AgentIdentity;
use otti_api::IdentityKey;
use url::Url;

use self::constant::*;

/// Builds valid synthetic labels shared by node and config tests.
pub fn build_test_labels() -> BTreeMap<String, String> {
    BTreeMap::from([
        (TEST_LABEL_KEY.to_owned(), TEST_LABEL_VALUE.to_owned()),
        (
            TEST_ROUTE_VIA_KEY.to_owned(),
            TEST_ROUTE_VIA_VALUE.to_owned(),
        ),
    ])
}

/// Builds a resolved test agent config with a short interval for loop tests.
pub fn build_test_agent_config(state_dir: PathBuf) -> AgentConfig {
    AgentConfig {
        format: agent_constant::AGENT_CONFIG_FORMAT,
        server_url: Url::parse(SYNTHETIC_SERVER_URL).expect("valid test server URL"),
        name: TEST_AGENT_NAME.to_owned(),
        kind: AgentKind::Machine,
        state_dir,
        join_token: None,
        labels: build_test_labels(),
        native_services: Vec::new(),
        collectors: Vec::new(),
        heartbeat_interval_seconds: 1,
        snapshot_interval_seconds: 1,
    }
}

/// Builds a resolved test identity with a synthetic MAC key.
pub fn build_test_identity() -> AgentIdentity {
    AgentIdentity {
        reporter_id: TEST_REPORTER_ID.to_owned(),
        identity_weak: false,
        identity_keys: vec![IdentityKey::MacAddress(TEST_MAC_ADDRESS_ONE.to_owned())],
    }
}

/// Returns the platform metadata expected on the test host.
pub fn get_expected_platform() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        agent_constant::PLATFORM_MACOS
    }
    #[cfg(not(target_os = "macos"))]
    {
        agent_constant::PLATFORM_LINUX
    }
}

/// Builds a self node for collector and snapshot tests.
pub fn build_test_self_node() -> SelfNode {
    SelfNode {
        name: TEST_AGENT_NAME.to_owned(),
        kind: AgentKind::Machine,
        labels: build_test_labels(),
        platform: get_expected_platform().to_owned(),
        identity_keys: Vec::new(),
    }
}

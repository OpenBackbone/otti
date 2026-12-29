#![allow(
    dead_code,
    reason = "each test binary uses a different subset of shared test helpers"
)]

//! Helpers and fixtures shared by the integration tests.

pub mod constant;
pub mod fake_api;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, PoisonError};

use otti_agent::SelfNode;
use otti_agent::config::{AgentConfig, AgentKind};
use otti_agent::constant as agent_constant;
use otti_agent::identity::AgentIdentity;
use otti_api::IdentityKey;
use otti_test_support::constant::SYNTHETIC_SERVER_URL;
use url::Url;

use self::constant::*;

/// State of a blocking test gate shared between a worker thread and a test.
struct CallGateState {
    entered: bool,
    released: bool,
}

/// Deterministic blocking gate for stalled API calls and collectors in tests.
pub struct CallGate {
    state: Mutex<CallGateState>,
    condvar: Condvar,
}

impl CallGate {
    /// Builds an unreleased gate with no waiter yet.
    pub fn new() -> Self {
        Self {
            state: Mutex::new(CallGateState {
                entered: false,
                released: false,
            }),
            condvar: Condvar::new(),
        }
    }

    /// Blocks the calling worker until the test releases the gate.
    pub fn wait_until_released(&self) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.entered = true;
        self.condvar.notify_all();
        while !state.released {
            state = self
                .condvar
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Blocks the caller until a worker has reached the gate or the gate is released.
    pub fn wait_until_entered(&self) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        while !state.entered && !state.released {
            state = self
                .condvar
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Releases every worker waiting at the gate.
    pub fn release(&self) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.released = true;
        self.condvar.notify_all();
    }
}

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
        metadata: BTreeMap::new(),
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
        metadata: BTreeMap::new(),
        platform: get_expected_platform().to_owned(),
        identity_keys: Vec::new(),
    }
}

//! Server-side configuration: liveness timers and rule severities.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::constant::{
    DEFAULT_BOOT_GRACE_SECONDS, DEFAULT_CHANGE_LEASE_SECONDS, DEFAULT_CLOCK_SKEW_SECONDS,
    DEFAULT_HEARTBEAT_TTL_SECONDS, DEFAULT_MAX_CHANGE_LEASE_SECONDS, DEFAULT_MAX_METADATA_BYTES,
};
use crate::rules::RuleId;

/// Tuning of liveness derivation and rule reporting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Lease time-to-live for agent heartbeats, in seconds. Default 45.
    pub heartbeat_ttl_seconds: u32,
    /// Seconds after server startup before an agent lease can expire. Default 90.
    pub boot_grace_seconds: u32,
    /// Maximum allowed clock difference of a heartbeat before `clock.skew` is
    /// emitted, in seconds. Default 30.
    pub clock_skew_seconds: u32,
    /// Largest metadata JSON one node may carry, in bytes.
    pub max_metadata_bytes: u32,
    /// Lease length of a coordination change that does not request one, in
    /// seconds. Default 3600.
    pub change_lease_seconds: u32,
    /// Largest lease length a coordination change may request, in seconds.
    /// Default 86400.
    pub max_change_lease_seconds: u32,
    /// Per-rule severity overrides; absent rules use the default level.
    pub severities: BTreeMap<RuleId, Level>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            heartbeat_ttl_seconds: DEFAULT_HEARTBEAT_TTL_SECONDS,
            boot_grace_seconds: DEFAULT_BOOT_GRACE_SECONDS,
            clock_skew_seconds: DEFAULT_CLOCK_SKEW_SECONDS,
            max_metadata_bytes: DEFAULT_MAX_METADATA_BYTES,
            change_lease_seconds: DEFAULT_CHANGE_LEASE_SECONDS,
            max_change_lease_seconds: DEFAULT_MAX_CHANGE_LEASE_SECONDS,
            severities: BTreeMap::new(),
        }
    }
}

/// Reasons the coordination change lease configuration is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidConfig {
    /// The default change lease is zero.
    #[error("change_lease_seconds must be at least 1")]
    ZeroChangeLease,
    /// The default change lease exceeds the maximum.
    #[error("change_lease_seconds must not exceed max_change_lease_seconds")]
    ChangeLeaseAboveMaximum,
}

impl Config {
    /// Effective severity of `rule`: the configured value or its default.
    pub fn get_level(&self, rule: RuleId) -> Level {
        match self.severities.get(&rule) {
            Some(level) => *level,
            None => rule.get_default_level(),
        }
    }

    /// Rejects a zero change lease or a default lease above the maximum.
    pub fn validate(&self) -> Result<(), InvalidConfig> {
        if self.change_lease_seconds == 0 {
            return Err(InvalidConfig::ZeroChangeLease);
        }
        if self.change_lease_seconds > self.max_change_lease_seconds {
            return Err(InvalidConfig::ChangeLeaseAboveMaximum);
        }
        Ok(())
    }
}

/// Severity setting of one rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Fails a check.
    Error,
    /// Reported, does not fail.
    Warning,
    /// The rule is disabled and emits no violation.
    Off,
}

impl Level {
    /// The wire severity, or `None` when the rule is switched off.
    pub fn convert_to_severity(self) -> Option<otti_api::Severity> {
        match self {
            Level::Error => Some(otti_api::Severity::Error),
            Level::Warning => Some(otti_api::Severity::Warning),
            Level::Off => None,
        }
    }
}

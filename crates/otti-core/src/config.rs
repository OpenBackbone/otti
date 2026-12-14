//! Server-side configuration: liveness timers and rule severities.
//!
//! Durations are whole seconds on the wire and in the config file (#98
//! decision: integer-second durations, no duration crate). All defaults live
//! in [`Config::default`] and can be overridden field by field.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::constant::{
    DEFAULT_BOOT_GRACE_S, DEFAULT_CLOCK_SKEW_S, DEFAULT_HEARTBEAT_TTL_S, DEFAULT_PROXY_TTL_S,
};
use crate::rules::RuleId;

/// Tuning of liveness derivation and rule reporting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Lease time-to-live for agent heartbeats, in seconds. Default 45.
    pub heartbeat_ttl_s: u32,
    /// After server startup, no agent lease can expire for this many seconds.
    /// Default 90.
    pub boot_grace_s: u32,
    /// TTL used for a proxy report that does not set `ttl_s`. Default 24 h.
    pub proxy_ttl_default_s: u32,
    /// Maximum allowed `|sent_at - now|` of a heartbeat before `clock.skew`
    /// is emitted, in seconds. Default 30.
    pub clock_skew_s: u32,
    /// Per-rule severity overrides. A rule absent from the map uses
    /// [`RuleId::default_level`].
    pub severities: BTreeMap<RuleId, Level>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            heartbeat_ttl_s: DEFAULT_HEARTBEAT_TTL_S,
            boot_grace_s: DEFAULT_BOOT_GRACE_S,
            proxy_ttl_default_s: DEFAULT_PROXY_TTL_S,
            clock_skew_s: DEFAULT_CLOCK_SKEW_S,
            severities: BTreeMap::new(),
        }
    }
}

impl Config {
    /// Effective severity of `rule`: the configured value, or
    /// [`RuleId::default_level`] when the rule is not listed.
    pub fn level(&self, rule: RuleId) -> Level {
        match self.severities.get(&rule) {
            Some(level) => *level,
            None => rule.default_level(),
        }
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
    pub fn severity(self) -> Option<otti_api::Severity> {
        match self {
            Level::Error => Some(otti_api::Severity::Error),
            Level::Warning => Some(otti_api::Severity::Warning),
            Level::Off => None,
        }
    }
}

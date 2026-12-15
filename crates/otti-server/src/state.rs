//! Shared handler state and the injectable time source.

use std::sync::Arc;

use otti_api::Timestamp;
use otti_core::store::Store;

use crate::config::ServerConfig;

/// Source of the server's current time, injectable for deterministic tests.
pub trait Clock: Send + Sync {
    /// Returns the current server time.
    fn get_now(&self) -> Timestamp;
}

/// Wall-clock implementation of [`Clock`] backed by the operating system.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn get_now(&self) -> Timestamp {
        Timestamp(time::OffsetDateTime::now_utc())
    }
}

/// State shared by every HTTP handler and blocking store task.
#[derive(Clone)]
pub struct AppState {
    /// Database store shared through an `Arc` for blocking tasks.
    pub store: Arc<Store>,
    /// Effective server configuration.
    pub config: Arc<ServerConfig>,
    /// Time source used for every `now` in handlers.
    pub clock: Arc<dyn Clock>,
    /// Time the server started, used by the boot grace period.
    pub server_boot: Timestamp,
}

impl AppState {
    /// Assembles handler state from its long-lived parts.
    pub fn build(
        store: Arc<Store>,
        config: ServerConfig,
        clock: Arc<dyn Clock>,
        server_boot: Timestamp,
    ) -> AppState {
        AppState {
            store,
            config: Arc::new(config),
            clock,
            server_boot,
        }
    }

    /// Returns the current server time from the injected clock.
    pub fn get_now(&self) -> Timestamp {
        self.clock.get_now()
    }
}

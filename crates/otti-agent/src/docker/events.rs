//! Docker daemon event watching, reconnect backoff and rescan triggers.

use std::collections::HashMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::{Duration as StdDuration, Instant as StdInstant};

use bollard::models::{EventMessage, EventMessageTypeEnum};
use bollard::query_parameters::{EventsOptions, EventsOptionsBuilder};
use futures_util::StreamExt;
use time::OffsetDateTime;
use tokio::sync::mpsc;

use crate::agent::RescanTrigger;
use crate::constant::{
    COLLECTOR_ERROR_LOG_PREFIX, DOCKER_EVENT_ACTION_DETAIL_SEPARATOR, DOCKER_EVENT_ERROR_PREFIX,
    DOCKER_EVENT_FAILURE_LOG_INTERVAL_SECONDS, DOCKER_EVENT_FILTER_TYPE_KEY,
    DOCKER_EVENT_RECONNECT_BACKOFF_MULTIPLIER, DOCKER_EVENT_RECONNECT_DELAY_SECONDS,
    DOCKER_EVENT_RECONNECT_MAX_DELAY_SECONDS, DOCKER_EVENT_TYPE_CONTAINER,
    DOCKER_RESYNC_EVENT_ACTIONS,
};

use super::source::connect_bollard_docker;

/// Sends a rescan trigger without blocking, returning false when the receiver
/// is closed.
pub fn try_send_rescan_trigger(trigger: &mpsc::Sender<RescanTrigger>) -> bool {
    match trigger.try_send(RescanTrigger) {
        Ok(()) | Err(mpsc::error::TrySendError::Full(_)) => true,
        Err(mpsc::error::TrySendError::Closed(_)) => false,
    }
}

/// Whether a Docker container event action can change Compose service nodes.
pub fn should_rescan_for_docker_event(action: &str) -> bool {
    let action_name = action
        .split(DOCKER_EVENT_ACTION_DETAIL_SEPARATOR)
        .next()
        .map(str::trim)
        .unwrap_or_default();
    DOCKER_RESYNC_EVENT_ACTIONS.contains(&action_name)
}

/// Watches Docker daemon container events and requests full snapshot resyncs.
///
/// A stream end or error reconnects and triggers a resync because events may
/// have been missed while the stream was down.
pub struct DockerEventWatcher {
    socket: PathBuf,
}

/// Whether a Docker event stream attempt failed while connecting or streaming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockerEventFailureKind {
    /// Connecting to the daemon's event stream failed.
    Connect,
    /// The open event stream returned an error.
    Stream,
}

/// Exponential backoff between Docker event stream reconnect attempts.
pub struct ReconnectBackoff {
    next_delay: StdDuration,
}

impl Default for ReconnectBackoff {
    fn default() -> Self {
        Self::new()
    }
}

impl ReconnectBackoff {
    /// Starts the backoff at the base reconnect delay.
    pub fn new() -> Self {
        Self {
            next_delay: StdDuration::from_secs(DOCKER_EVENT_RECONNECT_DELAY_SECONDS),
        }
    }

    /// Returns the delay before the next attempt and grows the following one.
    pub fn next_delay(&mut self) -> StdDuration {
        let delay = self.next_delay;
        let maximum = StdDuration::from_secs(DOCKER_EVENT_RECONNECT_MAX_DELAY_SECONDS);
        self.next_delay = std::cmp::min(
            delay.saturating_mul(DOCKER_EVENT_RECONNECT_BACKOFF_MULTIPLIER),
            maximum,
        );
        delay
    }

    /// Returns the backoff to the base delay after a successful connection.
    pub fn reset(&mut self) {
        self.next_delay = StdDuration::from_secs(DOCKER_EVENT_RECONNECT_DELAY_SECONDS);
    }
}

/// Rate-limits repeated Docker event failure logs to transitions and a slow interval.
#[derive(Default)]
pub struct FailureLogThrottle {
    last_failure: Option<(DockerEventFailureKind, StdInstant)>,
}

impl FailureLogThrottle {
    /// Starts with no failure seen, so the first failure is logged.
    pub fn new() -> Self {
        Self::default()
    }

    /// Forgets the last failure after the stream recovers.
    pub fn reset(&mut self) {
        self.last_failure = None;
    }

    /// Returns whether a failure of `kind` at `now` should be logged.
    pub fn should_log(&mut self, kind: DockerEventFailureKind, now: StdInstant) -> bool {
        let should_log = match self.last_failure {
            None => true,
            Some((last_kind, last_at)) => {
                last_kind != kind
                    || now.saturating_duration_since(last_at)
                        >= StdDuration::from_secs(DOCKER_EVENT_FAILURE_LOG_INTERVAL_SECONDS)
            }
        };
        if should_log {
            self.last_failure = Some((kind, now));
        }
        should_log
    }
}

impl DockerEventWatcher {
    /// Builds a watcher for the Docker daemon listening on `socket`.
    pub fn new(socket: &Path) -> Self {
        Self {
            socket: socket.to_path_buf(),
        }
    }

    /// Listens for container events until `shutdown` resolves, sending a
    /// [`RescanTrigger`] for each event that can change Compose services.
    pub async fn run<F>(&mut self, trigger: mpsc::Sender<RescanTrigger>, shutdown: F)
    where
        F: Future<Output = ()> + Send,
    {
        let shutdown = shutdown;
        tokio::pin!(shutdown);
        let mut backoff = ReconnectBackoff::new();
        let mut failure_log = FailureLogThrottle::new();
        loop {
            let docker = match connect_bollard_docker(&self.socket) {
                Ok(docker) => docker,
                Err(error) => {
                    if failure_log.should_log(DockerEventFailureKind::Connect, StdInstant::now()) {
                        eprintln!("{COLLECTOR_ERROR_LOG_PREFIX}{error}");
                    }
                    if wait_for_reconnect(&mut backoff, shutdown.as_mut()).await {
                        return;
                    }
                    continue;
                }
            };
            // Capture the replay start immediately before the rescan trigger so
            // events emitted until the stream subscribes are replayed by Docker.
            let since = get_current_docker_events_since();
            if !try_send_rescan_trigger(&trigger) {
                return;
            }
            let options = build_events_options(&since);
            let mut events = Box::pin(docker.events(Some(options)));
            loop {
                let should_rescan = tokio::select! {
                    biased;
                    _ = shutdown.as_mut() => return,
                    next = events.next() => {
                        match next {
                            Some(Ok(message)) => {
                                // Bollard opens the events stream lazily; the
                                // first message confirms a live connection.
                                backoff.reset();
                                failure_log.reset();
                                is_rescan_event(&message)
                            }
                            Some(Err(error)) => {
                                if failure_log.should_log(DockerEventFailureKind::Stream, StdInstant::now()) {
                                    eprintln!("{COLLECTOR_ERROR_LOG_PREFIX}{DOCKER_EVENT_ERROR_PREFIX}{error}");
                                }
                                break;
                            }
                            None => break,
                        }
                    }
                };
                if should_rescan && !try_send_rescan_trigger(&trigger) {
                    return;
                }
            }
            if wait_for_reconnect(&mut backoff, shutdown.as_mut()).await {
                return;
            }
        }
    }
}

/// Returns the current Unix time in whole seconds accepted by Docker's `since`
/// parameter; the experimental daemon rejects RFC3339 timestamps here.
fn get_current_docker_events_since() -> String {
    OffsetDateTime::now_utc().unix_timestamp().to_string()
}

/// Builds the server-side filter and replay start for container event messages.
fn build_events_options(since: &str) -> EventsOptions {
    let filters = HashMap::from([(
        DOCKER_EVENT_FILTER_TYPE_KEY.to_owned(),
        vec![DOCKER_EVENT_TYPE_CONTAINER.to_owned()],
    )]);
    EventsOptionsBuilder::new()
        .filters(&filters)
        .since(since)
        .build()
}

/// Whether an event message is a container event that can change services.
fn is_rescan_event(message: &EventMessage) -> bool {
    match message.typ {
        Some(EventMessageTypeEnum::CONTAINER) => message
            .action
            .as_deref()
            .map(should_rescan_for_docker_event)
            .unwrap_or(false),
        _ => false,
    }
}

/// Waits to reconnect, returning true when shutdown wins.
async fn wait_for_reconnect<F>(backoff: &mut ReconnectBackoff, shutdown: Pin<&mut F>) -> bool
where
    F: Future<Output = ()>,
{
    let delay = backoff.next_delay();
    tokio::select! {
        biased;
        _ = shutdown => true,
        _ = tokio::time::sleep(delay) => false,
    }
}

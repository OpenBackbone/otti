//! HTTP client for the agent's Otti API calls.

use otti_api::{Heartbeat, HeartbeatReply, JoinRequest, JoinResponse, Leaving, Problem, Report};
use url::Url;

/// Errors returned by an agent API call.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApiError {
    /// The server rejected authentication with a `401` or `403` problem.
    #[error("authentication rejected: {0:?}")]
    Auth(Box<Problem>),
    /// The server rejected the request with another client error problem.
    #[error("request rejected: {0:?}")]
    Rejected(Box<Problem>),
    /// A network, server or response failure that may succeed when retried.
    #[error("transient API error: {0}")]
    Transient(String),
}

/// Operations the agent performs against the Otti server.
pub trait AgentApi: Send + Sync {
    /// Exchanges a single-use join token for the reporter's collect token.
    fn exchange_join_token(
        &self,
        join_token: &str,
        request: &JoinRequest,
    ) -> Result<JoinResponse, ApiError>;

    /// Uploads a full snapshot report.
    fn put_report(&self, collect_token: &str, report: &Report) -> Result<(), ApiError>;

    /// Sends a heartbeat and returns the server's reply.
    fn send_heartbeat(
        &self,
        collect_token: &str,
        heartbeat: &Heartbeat,
    ) -> Result<HeartbeatReply, ApiError>;

    /// Sends a best-effort leaving message.
    fn send_leaving(&self, collect_token: &str, leaving: &Leaving) -> Result<(), ApiError>;
}

/// ureq-backed API client configured with system-root TLS, request timeouts
/// and no redirect that would forward the bearer token.
#[allow(dead_code)]
pub struct AgentApiClient {
    agent: ureq::Agent,
    server_url: Url,
}

impl AgentApiClient {
    /// Builds a client for the server at `server_url`.
    pub fn new(server_url: Url) -> Result<Self, ApiError> {
        let _ = server_url;
        todo!()
    }
}

impl AgentApi for AgentApiClient {
    fn exchange_join_token(
        &self,
        join_token: &str,
        request: &JoinRequest,
    ) -> Result<JoinResponse, ApiError> {
        let _ = (join_token, request);
        todo!()
    }

    fn put_report(&self, collect_token: &str, report: &Report) -> Result<(), ApiError> {
        let _ = (collect_token, report);
        todo!()
    }

    fn send_heartbeat(
        &self,
        collect_token: &str,
        heartbeat: &Heartbeat,
    ) -> Result<HeartbeatReply, ApiError> {
        let _ = (collect_token, heartbeat);
        todo!()
    }

    fn send_leaving(&self, collect_token: &str, leaving: &Leaving) -> Result<(), ApiError> {
        let _ = (collect_token, leaving);
        todo!()
    }
}

/// Classifies an HTTP error status and body into an API error, parsing RFC
/// 9457 problem bodies.
pub fn classify_http_error(status: u16, body: &str) -> ApiError {
    let _ = (status, body);
    todo!()
}

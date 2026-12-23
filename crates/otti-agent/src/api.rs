//! HTTP client for the agent's Otti API calls.

use otti_api::constant::{HEARTBEAT_PATH, JOIN_PATH, LEAVING_PATH, REPORTS_PATH};
use otti_api::{Heartbeat, HeartbeatReply, JoinRequest, JoinResponse, Leaving, Problem, Report};
use otti_shared::http::{
    HttpError, HttpStatusClass, build_endpoint_url, build_error_problem, build_http_agent,
    classify_http_status, read_empty_success, read_json_success, send_json_request,
};
use url::Url;

use crate::constant::AGENT_USER_AGENT;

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
/// and no redirect that would forward the bearer token. Request failure
/// messages redact credentials from the server URL.
pub struct AgentApiClient {
    agent: ureq::Agent,
    server_url: Url,
}

impl AgentApiClient {
    /// Builds a client for the server at `server_url`.
    pub fn new(server_url: Url) -> Result<Self, ApiError> {
        let agent = build_http_agent(AGENT_USER_AGENT);
        Ok(Self { agent, server_url })
    }
}

impl AgentApi for AgentApiClient {
    fn exchange_join_token(
        &self,
        join_token: &str,
        request: &JoinRequest,
    ) -> Result<JoinResponse, ApiError> {
        let url = build_endpoint_url(&self.server_url, JOIN_PATH);
        let response = send_json_request(&self.agent, &url, join_token, request)
            .map_err(map_agent_http_error)?;
        read_json_success(response).map_err(map_agent_http_error)
    }

    fn put_report(&self, collect_token: &str, report: &Report) -> Result<(), ApiError> {
        let url = build_endpoint_url(&self.server_url, REPORTS_PATH);
        let response = send_json_request(&self.agent, &url, collect_token, report)
            .map_err(map_agent_http_error)?;
        read_empty_success(response).map_err(map_agent_http_error)
    }

    fn send_heartbeat(
        &self,
        collect_token: &str,
        heartbeat: &Heartbeat,
    ) -> Result<HeartbeatReply, ApiError> {
        let url = build_endpoint_url(&self.server_url, HEARTBEAT_PATH);
        let response = send_json_request(&self.agent, &url, collect_token, heartbeat)
            .map_err(map_agent_http_error)?;
        read_json_success(response).map_err(map_agent_http_error)
    }

    fn send_leaving(&self, collect_token: &str, leaving: &Leaving) -> Result<(), ApiError> {
        let url = build_endpoint_url(&self.server_url, LEAVING_PATH);
        let response = send_json_request(&self.agent, &url, collect_token, leaving)
            .map_err(map_agent_http_error)?;
        read_empty_success(response).map_err(map_agent_http_error)
    }
}

/// Classifies an HTTP error status and body into an API error, parsing RFC
/// 9457 problem bodies and truncating non-problem fallback details.
pub fn classify_http_error(status: u16, body: &str) -> ApiError {
    let problem = build_error_problem(status, body);
    map_agent_http_error(HttpError::Problem {
        status,
        problem: Box::new(problem),
    })
}

fn map_agent_http_error(error: HttpError) -> ApiError {
    match error {
        HttpError::Problem { status, problem } => match classify_http_status(status) {
            HttpStatusClass::Authentication => ApiError::Auth(problem),
            HttpStatusClass::ClientError => ApiError::Rejected(problem),
            HttpStatusClass::Success | HttpStatusClass::ServerError => {
                ApiError::Transient(HttpError::Problem { status, problem }.to_string())
            }
        },
        error => ApiError::Transient(error.to_string()),
    }
}

//! HTTP client for the agent's Otti API calls.

use std::time::Duration;

use otti_api::constant::{
    AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_SEPARATOR, HEARTBEAT_PATH, JOIN_PATH,
    LEAVING_PATH, PROBLEM_TYPE_DEFAULT, REPORTS_PATH,
};
use otti_api::{Heartbeat, HeartbeatReply, JoinRequest, JoinResponse, Leaving, Problem, Report};
use serde::Serialize;
use serde::de::DeserializeOwned;
use ureq::tls::{RootCerts, TlsConfig};
use url::Url;

use crate::constant::{
    AGENT_USER_AGENT, API_CONNECT_TIMEOUT_SECONDS, API_GLOBAL_TIMEOUT_SECONDS,
    API_INVALID_RESPONSE_JSON_PREFIX, API_MAX_REDIRECTS, API_READ_TIMEOUT_SECONDS,
    API_REQUEST_FAILED_PREFIX, API_REQUEST_FAILED_SEPARATOR, API_RESPONSE_READ_FAILED_PREFIX,
    AUTHORIZATION_HEADER_NAME, FALLBACK_PROBLEM_CODE, FALLBACK_PROBLEM_TITLE,
    HTTP_ERROR_MESSAGE_PREFIX, HTTP_ERROR_STATUS_SEPARATOR, HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE,
    HTTP_STATUS_CLIENT_ERROR_MIN, HTTP_STATUS_FORBIDDEN, HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE,
    HTTP_STATUS_SUCCESS_MIN, HTTP_STATUS_UNAUTHORIZED, PROBLEM_CODE_DETAIL_SEPARATOR,
    URL_PATH_SEPARATOR,
};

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
pub struct AgentApiClient {
    agent: ureq::Agent,
    server_url: Url,
}

impl AgentApiClient {
    /// Builds a client for the server at `server_url`.
    pub fn new(server_url: Url) -> Result<Self, ApiError> {
        let tls_config = TlsConfig::builder()
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .tls_config(tls_config)
            .timeout_connect(Some(Duration::from_secs(API_CONNECT_TIMEOUT_SECONDS)))
            .timeout_global(Some(Duration::from_secs(API_GLOBAL_TIMEOUT_SECONDS)))
            .timeout_per_read(Some(Duration::from_secs(API_READ_TIMEOUT_SECONDS)))
            .max_redirects(API_MAX_REDIRECTS)
            .user_agent(AGENT_USER_AGENT)
            .build()
            .into();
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
        let response = send_json_request(&self.agent, &url, join_token, request)?;
        read_json_success(response)
    }

    fn put_report(&self, collect_token: &str, report: &Report) -> Result<(), ApiError> {
        let url = build_endpoint_url(&self.server_url, REPORTS_PATH);
        let response = send_json_request(&self.agent, &url, collect_token, report)?;
        read_empty_success(response)
    }

    fn send_heartbeat(
        &self,
        collect_token: &str,
        heartbeat: &Heartbeat,
    ) -> Result<HeartbeatReply, ApiError> {
        let url = build_endpoint_url(&self.server_url, HEARTBEAT_PATH);
        let response = send_json_request(&self.agent, &url, collect_token, heartbeat)?;
        read_json_success(response)
    }

    fn send_leaving(&self, collect_token: &str, leaving: &Leaving) -> Result<(), ApiError> {
        let url = build_endpoint_url(&self.server_url, LEAVING_PATH);
        let response = send_json_request(&self.agent, &url, collect_token, leaving)?;
        read_empty_success(response)
    }
}

/// Classifies an HTTP error status and body into an API error, parsing RFC
/// 9457 problem bodies.
pub fn classify_http_error(status: u16, body: &str) -> ApiError {
    let problem = parse_problem(body).unwrap_or_else(|| build_fallback_problem(status, body));
    if status == HTTP_STATUS_UNAUTHORIZED || status == HTTP_STATUS_FORBIDDEN {
        return ApiError::Auth(Box::new(problem));
    }
    if (HTTP_STATUS_CLIENT_ERROR_MIN..HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE).contains(&status) {
        return ApiError::Rejected(Box::new(problem));
    }
    let status_text = status.to_string();
    ApiError::Transient(
        [
            HTTP_ERROR_MESSAGE_PREFIX,
            status_text.as_str(),
            HTTP_ERROR_STATUS_SEPARATOR,
            problem.code.as_str(),
            PROBLEM_CODE_DETAIL_SEPARATOR,
            problem.detail.as_str(),
        ]
        .concat(),
    )
}

fn build_endpoint_url(server_url: &Url, endpoint_path: &str) -> Url {
    let mut url = server_url.clone();
    let base_path = server_url.path().trim_end_matches(URL_PATH_SEPARATOR);
    let mut path = String::with_capacity(base_path.len() + endpoint_path.len());
    path.push_str(base_path);
    path.push_str(endpoint_path);
    url.set_path(&path);
    url.set_query(None);
    url.set_fragment(None);
    url
}

fn build_bearer_authorization(token: &str) -> String {
    [
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        token,
    ]
    .concat()
}

fn send_json_request<B: Serialize>(
    agent: &ureq::Agent,
    url: &Url,
    token: &str,
    body: &B,
) -> Result<ureq::http::Response<ureq::Body>, ApiError> {
    let authorization = build_bearer_authorization(token);
    agent
        .post(url.as_str())
        .header_raw(AUTHORIZATION_HEADER_NAME, authorization.as_bytes())
        .send_json(body)
        .map_err(|error| {
            ApiError::Transient(format!(
                "{API_REQUEST_FAILED_PREFIX}{url}{API_REQUEST_FAILED_SEPARATOR}{error}"
            ))
        })
}

fn read_response_body(response: &mut ureq::http::Response<ureq::Body>) -> Result<String, ApiError> {
    response
        .body_mut()
        .read_to_string()
        .map_err(|error| ApiError::Transient(format!("{API_RESPONSE_READ_FAILED_PREFIX}{error}")))
}

fn is_success_status(status: u16) -> bool {
    (HTTP_STATUS_SUCCESS_MIN..HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE).contains(&status)
}

fn read_json_success<R: DeserializeOwned>(
    mut response: ureq::http::Response<ureq::Body>,
) -> Result<R, ApiError> {
    let status = response.status().as_u16();
    let body = read_response_body(&mut response)?;
    if !is_success_status(status) {
        return Err(classify_http_error(status, &body));
    }
    serde_json::from_str(&body)
        .map_err(|error| ApiError::Transient(format!("{API_INVALID_RESPONSE_JSON_PREFIX}{error}")))
}

fn read_empty_success(mut response: ureq::http::Response<ureq::Body>) -> Result<(), ApiError> {
    let status = response.status().as_u16();
    let body = read_response_body(&mut response)?;
    if is_success_status(status) {
        return Ok(());
    }
    Err(classify_http_error(status, &body))
}

fn parse_problem(body: &str) -> Option<Problem> {
    serde_json::from_str(body).ok()
}

fn build_fallback_problem(status: u16, body: &str) -> Problem {
    Problem {
        problem_type: PROBLEM_TYPE_DEFAULT.to_owned(),
        title: FALLBACK_PROBLEM_TITLE.to_owned(),
        status,
        detail: body.trim().to_owned(),
        code: FALLBACK_PROBLEM_CODE.to_owned(),
        candidates: Vec::new(),
        conflicts: Vec::new(),
    }
}

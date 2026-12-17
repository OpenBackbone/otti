//! Blocking HTTP client and RFC 9457 problem classification.

use otti_api::{Impact, JoinTokenCreateRequest, NodeLookup, Problem, TokenCreateResponse};
use url::Url;

/// Classification of an API problem that decides the CLI outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemClass {
    /// An invalid request or missing capability.
    Usage,
    /// Missing or rejected credentials.
    Authentication,
    /// A domain outcome such as no match or ambiguity.
    Domain,
    /// A server-side or unexpected failure.
    Server,
}

/// Errors returned by an Otti API call.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApiError {
    /// The request could not reach the server or read its response.
    #[error("connection error: {0}")]
    Connection(String),
    /// The response body was not valid JSON for the endpoint.
    #[error("invalid response: {0}")]
    InvalidResponse(String),
    /// The server answered with an RFC 9457 problem.
    #[error("server problem: {0:?}")]
    Problem(Box<Problem>),
}

/// Blocking HTTP client for the Otti `/v1` API.
pub struct ApiClient {
    agent: ureq::Agent,
    server_url: Url,
}

impl ApiClient {
    /// Builds a client for the server at `server_url`.
    pub fn new(server_url: Url) -> Result<Self, ApiError> {
        let _ = server_url;
        todo!()
    }

    /// Returns the current graph from `GET /v1/graph`.
    pub fn get_graph(&self, token: &str) -> Result<serde_json::Value, ApiError> {
        let _ = (&self.agent, &self.server_url, token);
        todo!()
    }

    /// Looks up nodes matching `query` through `GET /v1/nodes`.
    pub fn lookup_nodes(&self, token: &str, query: &str) -> Result<NodeLookup, ApiError> {
        let _ = (&self.agent, &self.server_url, token, query);
        todo!()
    }

    /// Returns the impact of a root failure through `GET /v1/impact`.
    pub fn compute_impact(&self, token: &str, root: &str) -> Result<Impact, ApiError> {
        let _ = (&self.agent, &self.server_url, token, root);
        todo!()
    }

    /// Creates a single-use join token through `POST /v1/join-tokens`.
    pub fn create_join_token(
        &self,
        token: &str,
        request: &JoinTokenCreateRequest,
    ) -> Result<TokenCreateResponse, ApiError> {
        let _ = (&self.agent, &self.server_url, token, request);
        todo!()
    }
}

/// Parses an RFC 9457 problem body, or returns `None` when it is not one.
pub fn parse_problem(body: &str) -> Option<Problem> {
    let _ = body;
    todo!()
}

/// Parses a JSON response body into `Response`.
pub fn parse_json_response<Response: serde::de::DeserializeOwned>(
    body: &str,
) -> Result<Response, ApiError> {
    let _ = body;
    todo!()
}

/// Classifies an RFC 9457 problem into the CLI outcome category.
pub fn classify_problem(problem: &Problem) -> ProblemClass {
    let _ = problem;
    todo!()
}

/// Classifies an HTTP error status and body into an API error.
pub fn classify_http_error(status: u16, body: &str) -> ApiError {
    let _ = (status, body);
    todo!()
}

//! Blocking HTTP client and RFC 9457 problem classification.

use otti_api::constant::{
    CHANGE_ABANDON_PATH, CHANGE_CLOSE_PATH, CHANGE_PATH, CHANGE_RENEW_PATH, CHANGES_PATH,
    CHECK_PATH, GRAPH_PATH, IMPACT_PATH, IMPACT_ROOT_PARAMETER, JOIN_PATH, JOIN_TOKENS_PATH,
    META_PATH, NODES_PATH, NODES_QUERY_PARAMETER, PROBLEM_CODE_CHANGE_CONFLICT,
    PROBLEM_CODE_CHANGE_NOT_FOUND, PROBLEM_CODE_CHANGE_NOT_OPEN,
    PROBLEM_CODE_CHANGE_TOUCH_AMBIGUOUS, PROBLEM_CODE_CHANGE_TOUCH_NOT_FOUND,
    PROBLEM_CODE_IMPACT_ROOT_AMBIGUOUS, PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND, REPORTS_PATH,
};
use otti_api::{
    Change, ChangeOpenRequest, ChangeOpenResponse, ChangeRenewRequest, Impact, JoinRequest,
    JoinResponse, JoinTokenCreateRequest, LabelCheckRequest, LabelCheckResponse, Meta, NodeLookup,
    Problem, Report, TokenCreateResponse,
};
use otti_shared::constant::{
    HTTP_ERROR_MESSAGE_PREFIX, HTTP_ERROR_STATUS_SEPARATOR, HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE,
    HTTP_STATUS_CLIENT_ERROR_MIN, HTTP_STATUS_FORBIDDEN, HTTP_STATUS_UNAUTHORIZED,
    PROBLEM_CODE_DETAIL_SEPARATOR, URL_PATH_SEPARATOR,
};
use otti_shared::http::{
    HttpError, build_endpoint_url, build_error_problem, build_http_agent, read_empty_success,
    read_json_success, send_get_request, send_get_request_with_optional_authorization,
    send_json_request,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use url::Url;

use crate::constant::{
    CHANGE_ID_PATH_PLACEHOLDER, CLI_USER_AGENT, HTTP_STATUS_CONFLICT, HTTP_STATUS_NOT_FOUND,
    PROBLEM_CANDIDATE_SEPARATOR, PROBLEM_CANDIDATES_PREFIX, PROBLEM_CANDIDATES_SUFFIX,
    PROBLEM_CONFLICTS_PREFIX, PROBLEM_CONFLICTS_SEPARATOR, PROBLEM_CONFLICTS_SUFFIX,
    SERVER_URL_CANNOT_BE_BASE_MESSAGE,
};
use crate::metadata_filter::{MetadataFilter, build_metadata_query_parameters};

pub use otti_shared::http::parse_problem;

/// Classification of an API problem that decides the CLI outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemClass {
    /// An invalid request or missing capability.
    Usage,
    /// Missing or rejected credentials.
    Authentication,
    /// A domain outcome such as no match or ambiguity.
    Domain,
    /// A change overlaps open changes and needs an explicit override.
    Conflict,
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
    #[error("{}", format_problem(.0))]
    Problem(Box<Problem>),
}

/// Blocking HTTP client for the Otti `/v1` API.
pub struct ApiClient {
    agent: ureq::Agent,
    server_url: Url,
}

/// Empty JSON object body sent to endpoints that take no request body.
#[derive(Debug, Serialize)]
struct EmptyRequestBody {}

/// Request body of `POST /v1/join-tokens` that omits an absent TTL.
#[derive(Debug, Serialize)]
struct JoinTokenCreateBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    ttl_seconds: Option<u32>,
}

impl ApiClient {
    /// Builds a client for the server at `server_url`.
    pub fn new(server_url: Url) -> Self {
        let agent = build_http_agent(CLI_USER_AGENT);
        Self { agent, server_url }
    }

    /// Returns the API and server versions through the unauthenticated
    /// `GET /v1/meta`.
    pub fn get_meta(&self) -> Result<Meta, ApiError> {
        let url = build_endpoint_url(&self.server_url, META_PATH);
        let response = send_get_request_with_optional_authorization(&self.agent, &url, None)
            .map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Returns the current graph filtered by metadata filters through
    /// `GET /v1/graph`, URL-encoding every filter value.
    pub fn get_graph(
        &self,
        token: &str,
        filters: &[MetadataFilter],
    ) -> Result<serde_json::Value, ApiError> {
        let mut url = build_endpoint_url(&self.server_url, GRAPH_PATH);
        if !filters.is_empty() {
            let mut pairs = url.query_pairs_mut();
            append_metadata_filter_pairs(&mut pairs, filters);
        }
        let response = send_get_request(&self.agent, &url, token).map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Looks up nodes matching an optional `query` and all metadata filters
    /// through `GET /v1/nodes`, URL-encoding every filter value.
    pub fn lookup_nodes(
        &self,
        token: &str,
        query: Option<&str>,
        filters: &[MetadataFilter],
    ) -> Result<NodeLookup, ApiError> {
        let mut url = build_endpoint_url(&self.server_url, NODES_PATH);
        if query.is_some() || !filters.is_empty() {
            let mut pairs = url.query_pairs_mut();
            if let Some(query) = query {
                pairs.append_pair(NODES_QUERY_PARAMETER, query);
            }
            append_metadata_filter_pairs(&mut pairs, filters);
        }
        let response = send_get_request(&self.agent, &url, token).map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Returns the impact of a root failure through `GET /v1/impact`.
    pub fn compute_impact(&self, token: &str, root: &str) -> Result<Impact, ApiError> {
        let url =
            build_query_endpoint_url(&self.server_url, IMPACT_PATH, IMPACT_ROOT_PARAMETER, root);
        let response = send_get_request(&self.agent, &url, token).map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Creates a single-use join token through `POST /v1/join-tokens`.
    pub fn create_join_token(
        &self,
        token: &str,
        request: &JoinTokenCreateRequest,
    ) -> Result<TokenCreateResponse, ApiError> {
        let url = build_endpoint_url(&self.server_url, JOIN_TOKENS_PATH);
        let body = JoinTokenCreateBody {
            ttl_seconds: request.ttl_seconds,
        };
        let response =
            send_json_request(&self.agent, &url, token, &body).map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Exchanges a single-use join token for a collect token through
    /// `POST /v1/join`.
    pub fn exchange_join_token(
        &self,
        join_token: &str,
        request: &JoinRequest,
    ) -> Result<JoinResponse, ApiError> {
        let url = build_endpoint_url(&self.server_url, JOIN_PATH);
        let response = send_json_request(&self.agent, &url, join_token, request)
            .map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Uploads a full proxy report through `POST /v1/reports`.
    pub fn put_report(&self, collect_token: &str, report: &Report) -> Result<(), ApiError> {
        let url = build_endpoint_url(&self.server_url, REPORTS_PATH);
        let response = send_json_request(&self.agent, &url, collect_token, report)
            .map_err(map_cli_http_error)?;
        read_empty_success(response).map_err(map_cli_http_error)
    }

    /// Checks candidate labels through `POST /v1/check`.
    pub fn check_labels(
        &self,
        token: &str,
        request: &LabelCheckRequest,
    ) -> Result<LabelCheckResponse, ApiError> {
        let url = build_endpoint_url(&self.server_url, CHECK_PATH);
        let response =
            send_json_request(&self.agent, &url, token, request).map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Lists effective-open changes through `GET /v1/changes`.
    pub fn list_changes(&self, token: &str) -> Result<Vec<Change>, ApiError> {
        let url = build_endpoint_url(&self.server_url, CHANGES_PATH);
        let response = send_get_request(&self.agent, &url, token).map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Opens a change through `POST /v1/changes` and returns its blast radius.
    pub fn open_change(
        &self,
        token: &str,
        request: &ChangeOpenRequest,
    ) -> Result<ChangeOpenResponse, ApiError> {
        let url = build_endpoint_url(&self.server_url, CHANGES_PATH);
        let response =
            send_json_request(&self.agent, &url, token, request).map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Reads one change through `GET /v1/changes/{id}`.
    pub fn get_change(&self, token: &str, id: &str) -> Result<Change, ApiError> {
        let url = build_change_endpoint_url(&self.server_url, CHANGE_PATH, id);
        let response = send_get_request(&self.agent, &url, token).map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Renews a change's lease through `POST /v1/changes/{id}/renew`.
    pub fn renew_change(
        &self,
        token: &str,
        id: &str,
        request: &ChangeRenewRequest,
    ) -> Result<Change, ApiError> {
        let url = build_change_endpoint_url(&self.server_url, CHANGE_RENEW_PATH, id);
        let response =
            send_json_request(&self.agent, &url, token, request).map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Closes a change through `POST /v1/changes/{id}/close`.
    pub fn close_change(&self, token: &str, id: &str) -> Result<Change, ApiError> {
        let url = build_change_endpoint_url(&self.server_url, CHANGE_CLOSE_PATH, id);
        let response = send_json_request(&self.agent, &url, token, &EmptyRequestBody {})
            .map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }

    /// Abandons a change through `POST /v1/changes/{id}/abandon`.
    pub fn abandon_change(&self, token: &str, id: &str) -> Result<Change, ApiError> {
        let url = build_change_endpoint_url(&self.server_url, CHANGE_ABANDON_PATH, id);
        let response = send_json_request(&self.agent, &url, token, &EmptyRequestBody {})
            .map_err(map_cli_http_error)?;
        read_json_success(response).map_err(map_cli_http_error)
    }
}

/// Parses a JSON response body into `Response`.
pub fn parse_json_response<Response: DeserializeOwned>(body: &str) -> Result<Response, ApiError> {
    otti_shared::http::parse_json_response(body).map_err(map_cli_http_error)
}

/// Classifies an RFC 9457 problem into the CLI outcome category.
pub fn classify_problem(problem: &Problem) -> ProblemClass {
    match (problem.code.as_str(), problem.status) {
        (PROBLEM_CODE_CHANGE_CONFLICT, _) => ProblemClass::Conflict,
        (PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND, HTTP_STATUS_NOT_FOUND)
        | (PROBLEM_CODE_IMPACT_ROOT_AMBIGUOUS, HTTP_STATUS_CONFLICT) => ProblemClass::Domain,
        (PROBLEM_CODE_CHANGE_NOT_FOUND, _)
        | (PROBLEM_CODE_CHANGE_TOUCH_NOT_FOUND, _)
        | (PROBLEM_CODE_CHANGE_TOUCH_AMBIGUOUS, _)
        | (PROBLEM_CODE_CHANGE_NOT_OPEN, _) => ProblemClass::Domain,
        _ => classify_problem_status(problem.status),
    }
}

/// Classifies an HTTP error status and body into an API error, using the
/// actual HTTP status for the problem.
pub fn classify_http_error(status: u16, body: &str) -> ApiError {
    let problem = build_error_problem(status, body);
    map_cli_http_error(HttpError::Problem {
        status,
        problem: Box::new(problem),
    })
}

fn map_cli_http_error(error: HttpError) -> ApiError {
    match error {
        HttpError::Problem {
            status,
            mut problem,
        } => {
            problem.status = status;
            ApiError::Problem(problem)
        }
        error @ HttpError::InvalidResponse { .. } => ApiError::InvalidResponse(error.to_string()),
        error => ApiError::Connection(error.to_string()),
    }
}

fn classify_problem_status(status: u16) -> ProblemClass {
    match status {
        HTTP_STATUS_UNAUTHORIZED | HTTP_STATUS_FORBIDDEN => ProblemClass::Authentication,
        status
            if (HTTP_STATUS_CLIENT_ERROR_MIN..HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE)
                .contains(&status) =>
        {
            ProblemClass::Usage
        }
        _ => ProblemClass::Server,
    }
}

fn format_problem(problem: &Problem) -> String {
    let status = problem.status.to_string();
    let mut message = [
        HTTP_ERROR_MESSAGE_PREFIX,
        status.as_str(),
        HTTP_ERROR_STATUS_SEPARATOR,
        problem.code.as_str(),
        PROBLEM_CODE_DETAIL_SEPARATOR,
        problem.detail.as_str(),
    ]
    .concat();
    if !problem.candidates.is_empty() {
        message.push_str(PROBLEM_CANDIDATES_PREFIX);
        message.push_str(&problem.candidates.join(PROBLEM_CANDIDATE_SEPARATOR));
        message.push_str(PROBLEM_CANDIDATES_SUFFIX);
    }
    if !problem.conflicts.is_empty() {
        message.push_str(PROBLEM_CONFLICTS_PREFIX);
        message.push_str(&problem.conflicts.join(PROBLEM_CONFLICTS_SEPARATOR));
        message.push_str(PROBLEM_CONFLICTS_SUFFIX);
    }
    message
}

fn build_change_endpoint_url(server_url: &Url, template: &str, id: &str) -> Url {
    let mut url = server_url.clone();
    url.set_query(None);
    url.set_fragment(None);
    {
        let mut segments = url
            .path_segments_mut()
            .expect(SERVER_URL_CANNOT_BE_BASE_MESSAGE);
        segments.pop_if_empty();
        for segment in template.split(URL_PATH_SEPARATOR) {
            if segment.is_empty() {
                continue;
            }
            let path_segment = match segment {
                segment if segment == CHANGE_ID_PATH_PLACEHOLDER => id,
                segment => segment,
            };
            segments.push(path_segment);
        }
    }
    url
}

fn build_query_endpoint_url(
    server_url: &Url,
    endpoint_path: &str,
    parameter: &str,
    value: &str,
) -> Url {
    let mut url = build_endpoint_url(server_url, endpoint_path);
    url.query_pairs_mut().append_pair(parameter, value);
    url
}

fn append_metadata_filter_pairs(
    pairs: &mut url::form_urlencoded::Serializer<'_, url::UrlQuery<'_>>,
    filters: &[MetadataFilter],
) {
    for (parameter, value) in build_metadata_query_parameters(filters) {
        pairs.append_pair(&parameter, &value);
    }
}

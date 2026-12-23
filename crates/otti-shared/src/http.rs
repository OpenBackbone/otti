//! Neutral blocking HTTP client helpers for the Otti `/v1` API.
//!
//! Agent and CLI keep their own `ApiError` types and map the neutral
//! [`HttpError`] returned here.

use std::fmt::Display;
use std::time::Duration;

use otti_api::Problem;
use otti_api::constant::{
    AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_NAME, AUTHORIZATION_HEADER_SEPARATOR,
    PROBLEM_TYPE_DEFAULT,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use ureq::Body;
use ureq::http::Response;
use ureq::tls::{RootCerts, TlsConfig};
use url::Url;

use crate::constant::{
    API_CONNECT_TIMEOUT_SECONDS, API_GLOBAL_TIMEOUT_SECONDS, API_INVALID_RESPONSE_JSON_PREFIX,
    API_MAX_REDIRECTS, API_READ_TIMEOUT_SECONDS, API_REQUEST_FAILED_PREFIX,
    API_REQUEST_FAILED_SEPARATOR, API_RESPONSE_READ_FAILED_PREFIX, FALLBACK_PROBLEM_CODE,
    FALLBACK_PROBLEM_DETAIL_MAX_LENGTH, FALLBACK_PROBLEM_TITLE, HTTP_ERROR_MESSAGE_PREFIX,
    HTTP_ERROR_STATUS_SEPARATOR, HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE,
    HTTP_STATUS_CLIENT_ERROR_MIN, HTTP_STATUS_FORBIDDEN, HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE,
    HTTP_STATUS_SUCCESS_MIN, HTTP_STATUS_UNAUTHORIZED, PROBLEM_CODE_DETAIL_SEPARATOR,
    URL_PATH_SEPARATOR,
};

/// Errors returned by the neutral HTTP helpers.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HttpError {
    /// The request could not reach the server or read its response.
    #[error("{message}")]
    RequestFailed {
        /// Complete failure message built by [`build_request_failed_message`].
        message: String,
    },
    /// Reading the response body failed.
    #[error("{prefix}{message}", prefix = API_RESPONSE_READ_FAILED_PREFIX)]
    ResponseReadFailed {
        /// Read error text without the message prefix.
        message: String,
    },
    /// The response body was not valid JSON for the endpoint.
    #[error("{prefix}{message}", prefix = API_INVALID_RESPONSE_JSON_PREFIX)]
    InvalidResponse {
        /// JSON parse error text without the message prefix.
        message: String,
    },
    /// The server answered with a non-success status and problem body.
    #[error(
        "{prefix}{status}{status_separator}{code}{detail_separator}{detail}",
        prefix = HTTP_ERROR_MESSAGE_PREFIX,
        status_separator = HTTP_ERROR_STATUS_SEPARATOR,
        detail_separator = PROBLEM_CODE_DETAIL_SEPARATOR,
        code = .problem.code,
        detail = .problem.detail,
    )]
    Problem {
        /// HTTP status of the response.
        status: u16,
        /// Parsed problem or fallback problem.
        problem: Box<Problem>,
    },
}

/// Classification of an HTTP status for error handling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpStatusClass {
    /// A 2xx success status.
    Success,
    /// A 401 or 403 authentication rejection.
    Authentication,
    /// Another 4xx client error.
    ClientError,
    /// A 5xx or unexpected status.
    ServerError,
}

/// Builds a ureq agent configured with system-root TLS, request timeouts and
/// no redirect that would forward the bearer token.
pub fn build_http_agent(user_agent: &str) -> ureq::Agent {
    let tls_config = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .tls_config(tls_config)
        .timeout_connect(Some(Duration::from_secs(API_CONNECT_TIMEOUT_SECONDS)))
        .timeout_global(Some(Duration::from_secs(API_GLOBAL_TIMEOUT_SECONDS)))
        .timeout_per_read(Some(Duration::from_secs(API_READ_TIMEOUT_SECONDS)))
        .max_redirects(API_MAX_REDIRECTS)
        .user_agent(user_agent)
        .build()
        .into()
}

/// Builds the endpoint URL under the server base path, dropping query and
/// fragment from the base URL.
pub fn build_endpoint_url(server_url: &Url, endpoint_path: &str) -> Url {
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

/// Builds the `Authorization: Bearer <token>` header value.
pub fn build_bearer_authorization(token: &str) -> String {
    [
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        token,
    ]
    .concat()
}

/// Builds a URL string with credentials removed for error messages.
pub fn build_redacted_url(url: &Url) -> String {
    let mut redacted = url.clone();
    let _ = redacted.set_username("");
    let _ = redacted.set_password(None);
    redacted.to_string()
}

/// Builds the neutral error message for a failed request, redacting
/// credentials from the URL as [`build_redacted_url`] does.
pub fn build_request_failed_message(url: &Url, error: &dyn Display) -> String {
    let url_text = build_redacted_url(url);
    let error_text = error.to_string();
    [
        API_REQUEST_FAILED_PREFIX,
        url_text.as_str(),
        API_REQUEST_FAILED_SEPARATOR,
        error_text.as_str(),
    ]
    .concat()
}

/// Sends a GET request with bearer authorization.
pub fn send_get_request(
    agent: &ureq::Agent,
    url: &Url,
    token: &str,
) -> Result<Response<Body>, HttpError> {
    let authorization = build_bearer_authorization(token);
    send_get_request_with_optional_authorization(agent, url, Some(&authorization))
}

/// Sends a GET request with optional prebuilt authorization header value.
pub fn send_get_request_with_optional_authorization(
    agent: &ureq::Agent,
    url: &Url,
    authorization: Option<&str>,
) -> Result<Response<Body>, HttpError> {
    let mut request = agent.get(url.as_str());
    if let Some(authorization) = authorization {
        request = request.header_raw(AUTHORIZATION_HEADER_NAME, authorization.as_bytes());
    }
    request.call().map_err(|error| HttpError::RequestFailed {
        message: build_request_failed_message(url, &error),
    })
}

/// Sends a JSON POST request with bearer authorization.
pub fn send_json_request<RequestBody: Serialize>(
    agent: &ureq::Agent,
    url: &Url,
    token: &str,
    body: &RequestBody,
) -> Result<Response<Body>, HttpError> {
    let authorization = build_bearer_authorization(token);
    agent
        .post(url.as_str())
        .header_raw(AUTHORIZATION_HEADER_NAME, authorization.as_bytes())
        .send_json(body)
        .map_err(|error| HttpError::RequestFailed {
            message: build_request_failed_message(url, &error),
        })
}

/// Reads a response body as UTF-8 text.
pub fn read_response_body(response: &mut Response<Body>) -> Result<String, HttpError> {
    response
        .body_mut()
        .read_to_string()
        .map_err(|error| HttpError::ResponseReadFailed {
            message: error.to_string(),
        })
}

/// Returns whether `status` is a 2xx success status.
pub fn is_success_status(status: u16) -> bool {
    (HTTP_STATUS_SUCCESS_MIN..HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE).contains(&status)
}

/// Classifies an HTTP status for error handling.
pub fn classify_http_status(status: u16) -> HttpStatusClass {
    match status {
        status if is_success_status(status) => HttpStatusClass::Success,
        HTTP_STATUS_UNAUTHORIZED | HTTP_STATUS_FORBIDDEN => HttpStatusClass::Authentication,
        status
            if (HTTP_STATUS_CLIENT_ERROR_MIN..HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE)
                .contains(&status) =>
        {
            HttpStatusClass::ClientError
        }
        _ => HttpStatusClass::ServerError,
    }
}

/// Parses a successful JSON response body into `ResponseBody`.
pub fn read_json_success<ResponseBody: DeserializeOwned>(
    mut response: Response<Body>,
) -> Result<ResponseBody, HttpError> {
    let status = response.status().as_u16();
    let body = read_response_body(&mut response)?;
    if !is_success_status(status) {
        return Err(build_problem_error(status, &body));
    }
    parse_json_response(&body)
}

/// Checks a successful empty response body.
pub fn read_empty_success(mut response: Response<Body>) -> Result<(), HttpError> {
    let status = response.status().as_u16();
    let body = read_response_body(&mut response)?;
    if !is_success_status(status) {
        return Err(build_problem_error(status, &body));
    }
    Ok(())
}

/// Parses a JSON response body into `ResponseBody`.
pub fn parse_json_response<ResponseBody: DeserializeOwned>(
    body: &str,
) -> Result<ResponseBody, HttpError> {
    serde_json::from_str(body).map_err(|error| HttpError::InvalidResponse {
        message: error.to_string(),
    })
}

/// Parses an RFC 9457 problem body, or returns `None` when it is not one.
pub fn parse_problem(body: &str) -> Option<Problem> {
    serde_json::from_str(body).ok()
}

/// Builds a fallback problem for a non-problem error response, keeping the
/// trimmed body truncated to `FALLBACK_PROBLEM_DETAIL_MAX_LENGTH` characters.
pub fn build_fallback_problem(status: u16, body: &str) -> Problem {
    Problem {
        problem_type: PROBLEM_TYPE_DEFAULT.to_owned(),
        title: FALLBACK_PROBLEM_TITLE.to_owned(),
        status,
        detail: body
            .trim()
            .chars()
            .take(FALLBACK_PROBLEM_DETAIL_MAX_LENGTH)
            .collect(),
        code: FALLBACK_PROBLEM_CODE.to_owned(),
        candidates: Vec::new(),
        conflicts: Vec::new(),
    }
}

/// Builds the problem of a non-success response, parsing its body or falling
/// back to a synthetic problem carrying `status`.
pub fn build_error_problem(status: u16, body: &str) -> Problem {
    parse_problem(body).unwrap_or_else(|| build_fallback_problem(status, body))
}

fn build_problem_error(status: u16, body: &str) -> HttpError {
    HttpError::Problem {
        status,
        problem: Box::new(build_error_problem(status, body)),
    }
}

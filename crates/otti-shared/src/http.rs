//! Neutral blocking HTTP client helpers for the Otti `/v1` API.
//!
//! Agent and CLI keep their own `ApiError` types and map the neutral
//! [`HttpError`] returned here.

use std::fmt::Display;

use otti_api::Problem;
use serde::Serialize;
use serde::de::DeserializeOwned;
use ureq::Body;
use ureq::http::Response;
use url::Url;

use crate::constant::{
    API_INVALID_RESPONSE_JSON_PREFIX, API_RESPONSE_READ_FAILED_PREFIX, HTTP_ERROR_MESSAGE_PREFIX,
    HTTP_ERROR_STATUS_SEPARATOR, PROBLEM_CODE_DETAIL_SEPARATOR,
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
pub fn build_http_agent(_user_agent: &str) -> ureq::Agent {
    todo!()
}

/// Builds the endpoint URL under the server base path, dropping query and
/// fragment from the base URL.
pub fn build_endpoint_url(_server_url: &Url, _endpoint_path: &str) -> Url {
    todo!()
}

/// Builds the `Authorization: Bearer <token>` header value.
pub fn build_bearer_authorization(_token: &str) -> String {
    todo!()
}

/// Builds a URL string with credentials removed for error messages.
pub fn build_redacted_url(_url: &Url) -> String {
    todo!()
}

/// Builds the neutral error message for a failed request, redacting
/// credentials from the URL as [`build_redacted_url`] does.
pub fn build_request_failed_message(_url: &Url, _error: &dyn Display) -> String {
    todo!()
}

/// Sends a GET request with bearer authorization.
pub fn send_get_request(
    _agent: &ureq::Agent,
    _url: &Url,
    _token: &str,
) -> Result<Response<Body>, HttpError> {
    todo!()
}

/// Sends a GET request with optional prebuilt authorization header value.
pub fn send_get_request_with_optional_authorization(
    _agent: &ureq::Agent,
    _url: &Url,
    _authorization: Option<&str>,
) -> Result<Response<Body>, HttpError> {
    todo!()
}

/// Sends a JSON POST request with bearer authorization.
pub fn send_json_request<RequestBody: Serialize>(
    _agent: &ureq::Agent,
    _url: &Url,
    _token: &str,
    _body: &RequestBody,
) -> Result<Response<Body>, HttpError> {
    todo!()
}

/// Reads a response body as UTF-8 text.
pub fn read_response_body(_response: &mut Response<Body>) -> Result<String, HttpError> {
    todo!()
}

/// Returns whether `status` is a 2xx success status.
pub fn is_success_status(_status: u16) -> bool {
    todo!()
}

/// Classifies an HTTP status for error handling.
pub fn classify_http_status(_status: u16) -> HttpStatusClass {
    todo!()
}

/// Parses a successful JSON response body into `ResponseBody`.
pub fn read_json_success<ResponseBody: DeserializeOwned>(
    _response: Response<Body>,
) -> Result<ResponseBody, HttpError> {
    todo!()
}

/// Checks a successful empty response body.
pub fn read_empty_success(_response: Response<Body>) -> Result<(), HttpError> {
    todo!()
}

/// Parses a JSON response body into `ResponseBody`.
pub fn parse_json_response<ResponseBody: DeserializeOwned>(
    _body: &str,
) -> Result<ResponseBody, HttpError> {
    todo!()
}

/// Parses an RFC 9457 problem body, or returns `None` when it is not one.
pub fn parse_problem(_body: &str) -> Option<Problem> {
    todo!()
}

/// Builds a fallback problem for a non-problem error response, keeping the
/// trimmed body truncated to `FALLBACK_PROBLEM_DETAIL_MAX_LENGTH` characters.
pub fn build_fallback_problem(_status: u16, _body: &str) -> Problem {
    todo!()
}

/// Builds the problem of a non-success response, parsing its body or falling
/// back to a synthetic problem carrying `status`.
pub fn build_error_problem(_status: u16, _body: &str) -> Problem {
    todo!()
}

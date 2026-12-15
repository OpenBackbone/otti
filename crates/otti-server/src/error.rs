//! HTTP errors rendered as RFC 9457 problem details.

use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use otti_api::Problem;
use otti_api::constant::{
    PROBLEM_CODE_INTERNAL, PROBLEM_CODE_METHOD_NOT_ALLOWED, PROBLEM_CODE_NOT_FOUND,
    PROBLEM_CODE_PAYLOAD_TOO_LARGE, PROBLEM_CONTENT_TYPE, PROBLEM_TYPE_DEFAULT,
};
use otti_core::store::StoreError;

use crate::constant::{
    PROBLEM_DETAIL_INTERNAL, PROBLEM_DETAIL_METHOD_NOT_ALLOWED, PROBLEM_DETAIL_NOT_FOUND,
    PROBLEM_DETAIL_PAYLOAD_TOO_LARGE, PROBLEM_TITLE_INTERNAL, PROBLEM_TITLE_METHOD_NOT_ALLOWED,
    PROBLEM_TITLE_NOT_FOUND, PROBLEM_TITLE_PAYLOAD_TOO_LARGE, SERVER_ERROR_LOG_PREFIX,
};

/// Builds a problem body from its wire fields.
fn build_problem(status: StatusCode, title: &str, detail: &str, code: &str) -> Problem {
    Problem {
        problem_type: PROBLEM_TYPE_DEFAULT.to_owned(),
        title: title.to_owned(),
        status: status.as_u16(),
        detail: detail.to_owned(),
        code: code.to_owned(),
    }
}

/// Errors of HTTP request handling, each rendered as `application/problem+json`.
#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    /// No route matched the request.
    #[error("no route matched the request")]
    RouteNotFound,
    /// The route exists but not for this HTTP method.
    #[error("method not allowed for this route")]
    MethodNotAllowed,
    /// The request body exceeded the configured limit.
    #[error("payload too large")]
    PayloadTooLarge,
    /// A store operation failed.
    #[error(transparent)]
    Store(#[from] StoreError),
    /// A blocking store task could not be completed.
    #[error("blocking task failed: {0}")]
    BlockingTask(String),
}

impl ServerError {
    /// Builds the RFC 9457 problem body for this error.
    pub fn build_problem(&self) -> Problem {
        match self {
            ServerError::RouteNotFound => build_problem(
                StatusCode::NOT_FOUND,
                PROBLEM_TITLE_NOT_FOUND,
                PROBLEM_DETAIL_NOT_FOUND,
                PROBLEM_CODE_NOT_FOUND,
            ),
            ServerError::MethodNotAllowed => build_problem(
                StatusCode::METHOD_NOT_ALLOWED,
                PROBLEM_TITLE_METHOD_NOT_ALLOWED,
                PROBLEM_DETAIL_METHOD_NOT_ALLOWED,
                PROBLEM_CODE_METHOD_NOT_ALLOWED,
            ),
            ServerError::PayloadTooLarge => build_problem(
                StatusCode::PAYLOAD_TOO_LARGE,
                PROBLEM_TITLE_PAYLOAD_TOO_LARGE,
                PROBLEM_DETAIL_PAYLOAD_TOO_LARGE,
                PROBLEM_CODE_PAYLOAD_TOO_LARGE,
            ),
            ServerError::Store(_) | ServerError::BlockingTask(_) => build_problem(
                StatusCode::INTERNAL_SERVER_ERROR,
                PROBLEM_TITLE_INTERNAL,
                PROBLEM_DETAIL_INTERNAL,
                PROBLEM_CODE_INTERNAL,
            ),
        }
    }

    /// Returns the HTTP status code of this error.
    pub fn get_status(&self) -> StatusCode {
        match self {
            ServerError::RouteNotFound => StatusCode::NOT_FOUND,
            ServerError::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            ServerError::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            ServerError::Store(_) | ServerError::BlockingTask(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }

    /// Writes the underlying cause of an internal error to stderr.
    fn log_internal_error(&self) {
        match self {
            ServerError::Store(error) => eprintln!("{SERVER_ERROR_LOG_PREFIX}{error}"),
            ServerError::BlockingTask(message) => eprintln!("{SERVER_ERROR_LOG_PREFIX}{message}"),
            ServerError::RouteNotFound
            | ServerError::MethodNotAllowed
            | ServerError::PayloadTooLarge => {}
        }
    }
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        self.log_internal_error();
        let status = self.get_status();
        let problem = self.build_problem();
        let mut response = (status, Json(problem)).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static(PROBLEM_CONTENT_TYPE),
        );
        response
    }
}

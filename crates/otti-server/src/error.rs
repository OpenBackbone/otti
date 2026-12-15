//! HTTP errors rendered as RFC 9457 problem details.

use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use otti_api::Problem;
use otti_api::constant::{
    PROBLEM_CODE_INTERNAL, PROBLEM_CODE_METHOD_NOT_ALLOWED, PROBLEM_CODE_NOT_FOUND,
    PROBLEM_CONTENT_TYPE, PROBLEM_TYPE_DEFAULT,
};
use otti_core::store::StoreError;

use crate::constant::{
    PROBLEM_DETAIL_INTERNAL, PROBLEM_DETAIL_METHOD_NOT_ALLOWED, PROBLEM_DETAIL_NOT_FOUND,
    PROBLEM_TITLE_INTERNAL, PROBLEM_TITLE_METHOD_NOT_ALLOWED, PROBLEM_TITLE_NOT_FOUND,
};

/// Errors of HTTP request handling, each rendered as `application/problem+json`.
#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    /// No route matched the request.
    #[error("no route matched the request")]
    RouteNotFound,
    /// The route exists but not for this HTTP method.
    #[error("method not allowed for this route")]
    MethodNotAllowed,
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
            ServerError::RouteNotFound => Problem {
                problem_type: PROBLEM_TYPE_DEFAULT.to_owned(),
                title: PROBLEM_TITLE_NOT_FOUND.to_owned(),
                status: StatusCode::NOT_FOUND.as_u16(),
                detail: PROBLEM_DETAIL_NOT_FOUND.to_owned(),
                code: PROBLEM_CODE_NOT_FOUND.to_owned(),
            },
            ServerError::MethodNotAllowed => Problem {
                problem_type: PROBLEM_TYPE_DEFAULT.to_owned(),
                title: PROBLEM_TITLE_METHOD_NOT_ALLOWED.to_owned(),
                status: StatusCode::METHOD_NOT_ALLOWED.as_u16(),
                detail: PROBLEM_DETAIL_METHOD_NOT_ALLOWED.to_owned(),
                code: PROBLEM_CODE_METHOD_NOT_ALLOWED.to_owned(),
            },
            ServerError::Store(_) | ServerError::BlockingTask(_) => Problem {
                problem_type: PROBLEM_TYPE_DEFAULT.to_owned(),
                title: PROBLEM_TITLE_INTERNAL.to_owned(),
                status: StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                detail: PROBLEM_DETAIL_INTERNAL.to_owned(),
                code: PROBLEM_CODE_INTERNAL.to_owned(),
            },
        }
    }

    /// Returns the HTTP status code of this error.
    pub fn get_status(&self) -> StatusCode {
        match self {
            ServerError::RouteNotFound => StatusCode::NOT_FOUND,
            ServerError::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            ServerError::Store(_) | ServerError::BlockingTask(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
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

//! HTTP errors rendered as RFC 9457 problem details.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use otti_api::Problem;
use otti_core::store::StoreError;

/// Errors of HTTP request handling, each rendered as `application/problem+json`.
#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    /// No route matched the request.
    #[error("no route matched the request")]
    RouteNotFound,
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
        todo!()
    }

    /// Returns the HTTP status code of this error.
    pub fn get_status(&self) -> StatusCode {
        todo!()
    }
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        todo!()
    }
}

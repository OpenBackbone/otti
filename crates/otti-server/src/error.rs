//! HTTP errors rendered as RFC 9457 problem details.

use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use otti_api::Problem;
use otti_api::constant::{
    PROBLEM_CODE_CHANGE_CONFLICT, PROBLEM_CODE_CHANGE_INVALID_LEASE, PROBLEM_CODE_CHANGE_NOT_FOUND,
    PROBLEM_CODE_CHANGE_NOT_OPEN, PROBLEM_CODE_CHANGE_TOUCH_AMBIGUOUS,
    PROBLEM_CODE_CHANGE_TOUCH_NOT_FOUND, PROBLEM_CODE_FORBIDDEN,
    PROBLEM_CODE_IMPACT_ROOT_AMBIGUOUS, PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND, PROBLEM_CODE_INTERNAL,
    PROBLEM_CODE_INVALID_REQUEST, PROBLEM_CODE_JOIN_TOKEN_INVALID, PROBLEM_CODE_METADATA_TOO_LARGE,
    PROBLEM_CODE_METHOD_NOT_ALLOWED, PROBLEM_CODE_NOT_FOUND, PROBLEM_CODE_PAYLOAD_TOO_LARGE,
    PROBLEM_CODE_UNAUTHORIZED, PROBLEM_CODE_UNKNOWN_INSTANCE,
    PROBLEM_CODE_UNSUPPORTED_REPORT_FORMAT, PROBLEM_CONTENT_TYPE, PROBLEM_TYPE_DEFAULT,
};
use otti_core::change::ChangeError;
use otti_core::store::StoreError;

use crate::constant::{
    PROBLEM_DETAIL_CHANGE_ACTOR_EMPTY, PROBLEM_DETAIL_CHANGE_CONFLICT,
    PROBLEM_DETAIL_CHANGE_INTENT_EMPTY, PROBLEM_DETAIL_CHANGE_INVALID_LEASE,
    PROBLEM_DETAIL_CHANGE_NOT_FOUND, PROBLEM_DETAIL_CHANGE_NOT_OPEN,
    PROBLEM_DETAIL_CHANGE_OVERRIDE_REASON_EMPTY, PROBLEM_DETAIL_CHANGE_TOUCH_AMBIGUOUS_SUFFIX,
    PROBLEM_DETAIL_CHANGE_TOUCH_NOT_FOUND_SUFFIX, PROBLEM_DETAIL_CHANGE_TOUCH_PREFIX,
    PROBLEM_DETAIL_CHANGE_TOUCHES_EMPTY, PROBLEM_DETAIL_FORBIDDEN,
    PROBLEM_DETAIL_IMPACT_ROOT_AMBIGUOUS, PROBLEM_DETAIL_IMPACT_ROOT_NOT_FOUND,
    PROBLEM_DETAIL_INTERNAL, PROBLEM_DETAIL_INVALID_JOIN_TOKEN,
    PROBLEM_DETAIL_METADATA_TOO_LARGE_PREFIX, PROBLEM_DETAIL_METADATA_TOO_LARGE_SEPARATOR,
    PROBLEM_DETAIL_METADATA_TOO_LARGE_SUFFIX, PROBLEM_DETAIL_METHOD_NOT_ALLOWED,
    PROBLEM_DETAIL_NOT_FOUND, PROBLEM_DETAIL_PAYLOAD_TOO_LARGE, PROBLEM_DETAIL_TOKEN_NOT_FOUND,
    PROBLEM_DETAIL_UNAUTHORIZED, PROBLEM_DETAIL_UNKNOWN_INSTANCE,
    PROBLEM_DETAIL_UNSUPPORTED_REPORT_FORMAT, PROBLEM_TITLE_CHANGE_CONFLICT,
    PROBLEM_TITLE_CHANGE_INVALID_LEASE, PROBLEM_TITLE_CHANGE_NOT_FOUND,
    PROBLEM_TITLE_CHANGE_NOT_OPEN, PROBLEM_TITLE_CHANGE_TOUCH_AMBIGUOUS,
    PROBLEM_TITLE_CHANGE_TOUCH_NOT_FOUND, PROBLEM_TITLE_FORBIDDEN,
    PROBLEM_TITLE_IMPACT_ROOT_AMBIGUOUS, PROBLEM_TITLE_IMPACT_ROOT_NOT_FOUND,
    PROBLEM_TITLE_INTERNAL, PROBLEM_TITLE_INVALID_JOIN_TOKEN, PROBLEM_TITLE_INVALID_REQUEST,
    PROBLEM_TITLE_METADATA_TOO_LARGE, PROBLEM_TITLE_METHOD_NOT_ALLOWED, PROBLEM_TITLE_NOT_FOUND,
    PROBLEM_TITLE_PAYLOAD_TOO_LARGE, PROBLEM_TITLE_UNAUTHORIZED, PROBLEM_TITLE_UNKNOWN_INSTANCE,
    PROBLEM_TITLE_UNSUPPORTED_REPORT_FORMAT, SERVER_ERROR_LOG_PREFIX, WWW_AUTHENTICATE_BEARER,
};

/// Builds the detail of a `413 metadata_too_large` problem from the node key
/// and the configured limit.
fn build_metadata_too_large_detail(key: &str, max_bytes: u32) -> String {
    format!(
        "{prefix}{key:?}{separator}{max_bytes}{suffix}",
        prefix = PROBLEM_DETAIL_METADATA_TOO_LARGE_PREFIX,
        separator = PROBLEM_DETAIL_METADATA_TOO_LARGE_SEPARATOR,
        suffix = PROBLEM_DETAIL_METADATA_TOO_LARGE_SUFFIX,
    )
}

/// Builds the detail of a change touch problem from the touch text and the
/// reason it failed.
fn build_change_touch_detail(touch: &str, suffix: &str) -> String {
    format!(
        "{prefix}{touch:?}{suffix}",
        prefix = PROBLEM_DETAIL_CHANGE_TOUCH_PREFIX,
        suffix = suffix,
    )
}

/// Builds a problem body from its wire fields.
fn build_problem(status: StatusCode, title: &str, detail: &str, code: &str) -> Problem {
    Problem {
        problem_type: PROBLEM_TYPE_DEFAULT.to_owned(),
        title: title.to_owned(),
        status: status.as_u16(),
        detail: detail.to_owned(),
        code: code.to_owned(),
        candidates: Vec::new(),
        conflicts: Vec::new(),
    }
}

/// Builds a problem body carrying candidate identifiers.
fn build_problem_with_candidates(
    status: StatusCode,
    title: &str,
    detail: &str,
    code: &str,
    candidates: Vec<String>,
) -> Problem {
    let mut problem = build_problem(status, title, detail, code);
    problem.candidates = candidates;
    problem
}

/// Builds a problem body carrying conflicting change IDs.
fn build_problem_with_conflicts(
    status: StatusCode,
    title: &str,
    detail: &str,
    code: &str,
    conflicts: Vec<String>,
) -> Problem {
    let mut problem = build_problem(status, title, detail, code);
    problem.conflicts = conflicts;
    problem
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
    /// The request has no valid bearer token, or its token is rejected.
    #[error("missing or invalid bearer token")]
    Unauthorized,
    /// The authenticated token lacks the scope the endpoint requires.
    #[error("the token scope does not allow this action")]
    Forbidden,
    /// The presented join token is missing, invalid, expired, revoked or used.
    #[error("the join token is invalid, expired, revoked or already used")]
    InvalidJoinToken,
    /// The request failed validation; the static text is the problem detail.
    #[error("{0}")]
    InvalidRequest(&'static str),
    /// No token has the ID named by a revoke request.
    #[error("no token has this ID")]
    TokenNotFound,
    /// The report format is not supported by this server.
    #[error("the report format is not supported by this server")]
    UnsupportedReportFormat,
    /// Node metadata exceeds `Config::max_metadata_bytes`.
    #[error("node metadata exceeds the configured limit")]
    MetadataTooLarge {
        /// Key of the node whose metadata is too large.
        key: String,
        /// Largest metadata the config allows, in bytes.
        max_bytes: u32,
    },
    /// The impact root query matched no node.
    #[error("the impact root query matched no node")]
    ImpactRootNotFound,
    /// The impact root query matched more than one node.
    #[error("the impact root query matched more than one node")]
    ImpactRootAmbiguous {
        /// Internal IDs of every matching node, sorted.
        candidates: Vec<String>,
    },
    /// A conflict resolution named an instance outside the reporter's lease.
    #[error("the instance is not the reporter's current or superseded instance")]
    ConflictUnknownInstance,
    /// No change has the requested ID.
    #[error("no change has this ID")]
    ChangeNotFound,
    /// A change touch matched no node.
    #[error("a change touch matched no node")]
    ChangeTouchNotFound {
        /// Touch text that matched no node.
        touch: String,
    },
    /// A change touch matched more than one node.
    #[error("a change touch matched more than one node")]
    ChangeTouchAmbiguous {
        /// Touch text that matched several nodes.
        touch: String,
        /// Internal IDs of the matching nodes, sorted.
        candidates: Vec<String>,
    },
    /// The change overlaps open changes.
    #[error("the change overlaps open changes")]
    ChangeConflict {
        /// IDs of the overlapping open changes, sorted.
        conflicts: Vec<String>,
    },
    /// The change is not open.
    #[error("the change is not open")]
    ChangeNotOpen,
    /// The requested change lease length is invalid.
    #[error("the change lease length is invalid")]
    ChangeInvalidLease,
    /// A store operation failed.
    #[error(transparent)]
    Store(StoreError),
    /// A blocking store task could not be completed.
    #[error("blocking task failed: {0}")]
    BlockingTask(String),
}

impl From<StoreError> for ServerError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Change(change_error) => ServerError::from(change_error),
            other => ServerError::Store(other),
        }
    }
}

impl From<ChangeError> for ServerError {
    fn from(error: ChangeError) -> Self {
        match error {
            ChangeError::NotFound { .. } => ServerError::ChangeNotFound,
            ChangeError::TouchNotFound { touch } => ServerError::ChangeTouchNotFound { touch },
            ChangeError::TouchAmbiguous { touch, candidates } => {
                ServerError::ChangeTouchAmbiguous { touch, candidates }
            }
            ChangeError::Conflict { conflicts } => ServerError::ChangeConflict { conflicts },
            ChangeError::NotOpen { .. } => ServerError::ChangeNotOpen,
            ChangeError::Forbidden { .. } => ServerError::Forbidden,
            ChangeError::InvalidLease { .. } => ServerError::ChangeInvalidLease,
            ChangeError::EmptyTouches => {
                ServerError::InvalidRequest(PROBLEM_DETAIL_CHANGE_TOUCHES_EMPTY)
            }
            ChangeError::EmptyIntent => {
                ServerError::InvalidRequest(PROBLEM_DETAIL_CHANGE_INTENT_EMPTY)
            }
            ChangeError::EmptyActor => {
                ServerError::InvalidRequest(PROBLEM_DETAIL_CHANGE_ACTOR_EMPTY)
            }
            ChangeError::EmptyOverrideReason => {
                ServerError::InvalidRequest(PROBLEM_DETAIL_CHANGE_OVERRIDE_REASON_EMPTY)
            }
        }
    }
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
            ServerError::Unauthorized => build_problem(
                StatusCode::UNAUTHORIZED,
                PROBLEM_TITLE_UNAUTHORIZED,
                PROBLEM_DETAIL_UNAUTHORIZED,
                PROBLEM_CODE_UNAUTHORIZED,
            ),
            ServerError::Forbidden => build_problem(
                StatusCode::FORBIDDEN,
                PROBLEM_TITLE_FORBIDDEN,
                PROBLEM_DETAIL_FORBIDDEN,
                PROBLEM_CODE_FORBIDDEN,
            ),
            ServerError::InvalidJoinToken => build_problem(
                StatusCode::UNAUTHORIZED,
                PROBLEM_TITLE_INVALID_JOIN_TOKEN,
                PROBLEM_DETAIL_INVALID_JOIN_TOKEN,
                PROBLEM_CODE_JOIN_TOKEN_INVALID,
            ),
            ServerError::InvalidRequest(detail) => build_problem(
                StatusCode::BAD_REQUEST,
                PROBLEM_TITLE_INVALID_REQUEST,
                detail,
                PROBLEM_CODE_INVALID_REQUEST,
            ),
            ServerError::TokenNotFound => build_problem(
                StatusCode::NOT_FOUND,
                PROBLEM_TITLE_NOT_FOUND,
                PROBLEM_DETAIL_TOKEN_NOT_FOUND,
                PROBLEM_CODE_NOT_FOUND,
            ),
            ServerError::UnsupportedReportFormat => build_problem(
                StatusCode::BAD_REQUEST,
                PROBLEM_TITLE_UNSUPPORTED_REPORT_FORMAT,
                PROBLEM_DETAIL_UNSUPPORTED_REPORT_FORMAT,
                PROBLEM_CODE_UNSUPPORTED_REPORT_FORMAT,
            ),
            ServerError::MetadataTooLarge { key, max_bytes } => build_problem(
                StatusCode::PAYLOAD_TOO_LARGE,
                PROBLEM_TITLE_METADATA_TOO_LARGE,
                &build_metadata_too_large_detail(key, *max_bytes),
                PROBLEM_CODE_METADATA_TOO_LARGE,
            ),
            ServerError::ImpactRootNotFound => build_problem(
                StatusCode::NOT_FOUND,
                PROBLEM_TITLE_IMPACT_ROOT_NOT_FOUND,
                PROBLEM_DETAIL_IMPACT_ROOT_NOT_FOUND,
                PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND,
            ),
            ServerError::ImpactRootAmbiguous { candidates } => build_problem_with_candidates(
                StatusCode::CONFLICT,
                PROBLEM_TITLE_IMPACT_ROOT_AMBIGUOUS,
                PROBLEM_DETAIL_IMPACT_ROOT_AMBIGUOUS,
                PROBLEM_CODE_IMPACT_ROOT_AMBIGUOUS,
                candidates.clone(),
            ),
            ServerError::ConflictUnknownInstance => build_problem(
                StatusCode::CONFLICT,
                PROBLEM_TITLE_UNKNOWN_INSTANCE,
                PROBLEM_DETAIL_UNKNOWN_INSTANCE,
                PROBLEM_CODE_UNKNOWN_INSTANCE,
            ),
            ServerError::ChangeNotFound => build_problem(
                StatusCode::NOT_FOUND,
                PROBLEM_TITLE_CHANGE_NOT_FOUND,
                PROBLEM_DETAIL_CHANGE_NOT_FOUND,
                PROBLEM_CODE_CHANGE_NOT_FOUND,
            ),
            ServerError::ChangeTouchNotFound { touch } => build_problem(
                StatusCode::NOT_FOUND,
                PROBLEM_TITLE_CHANGE_TOUCH_NOT_FOUND,
                &build_change_touch_detail(touch, PROBLEM_DETAIL_CHANGE_TOUCH_NOT_FOUND_SUFFIX),
                PROBLEM_CODE_CHANGE_TOUCH_NOT_FOUND,
            ),
            ServerError::ChangeTouchAmbiguous { touch, candidates } => {
                build_problem_with_candidates(
                    StatusCode::CONFLICT,
                    PROBLEM_TITLE_CHANGE_TOUCH_AMBIGUOUS,
                    &build_change_touch_detail(touch, PROBLEM_DETAIL_CHANGE_TOUCH_AMBIGUOUS_SUFFIX),
                    PROBLEM_CODE_CHANGE_TOUCH_AMBIGUOUS,
                    candidates.clone(),
                )
            }
            ServerError::ChangeConflict { conflicts } => build_problem_with_conflicts(
                StatusCode::CONFLICT,
                PROBLEM_TITLE_CHANGE_CONFLICT,
                PROBLEM_DETAIL_CHANGE_CONFLICT,
                PROBLEM_CODE_CHANGE_CONFLICT,
                conflicts.clone(),
            ),
            ServerError::ChangeNotOpen => build_problem(
                StatusCode::CONFLICT,
                PROBLEM_TITLE_CHANGE_NOT_OPEN,
                PROBLEM_DETAIL_CHANGE_NOT_OPEN,
                PROBLEM_CODE_CHANGE_NOT_OPEN,
            ),
            ServerError::ChangeInvalidLease => build_problem(
                StatusCode::BAD_REQUEST,
                PROBLEM_TITLE_CHANGE_INVALID_LEASE,
                PROBLEM_DETAIL_CHANGE_INVALID_LEASE,
                PROBLEM_CODE_CHANGE_INVALID_LEASE,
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
            ServerError::RouteNotFound
            | ServerError::TokenNotFound
            | ServerError::ImpactRootNotFound
            | ServerError::ChangeNotFound
            | ServerError::ChangeTouchNotFound { .. } => StatusCode::NOT_FOUND,
            ServerError::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            ServerError::PayloadTooLarge | ServerError::MetadataTooLarge { .. } => {
                StatusCode::PAYLOAD_TOO_LARGE
            }
            ServerError::Unauthorized | ServerError::InvalidJoinToken => StatusCode::UNAUTHORIZED,
            ServerError::Forbidden => StatusCode::FORBIDDEN,
            ServerError::InvalidRequest(_)
            | ServerError::UnsupportedReportFormat
            | ServerError::ChangeInvalidLease => StatusCode::BAD_REQUEST,
            ServerError::ConflictUnknownInstance
            | ServerError::ImpactRootAmbiguous { .. }
            | ServerError::ChangeTouchAmbiguous { .. }
            | ServerError::ChangeConflict { .. }
            | ServerError::ChangeNotOpen => StatusCode::CONFLICT,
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
            | ServerError::PayloadTooLarge
            | ServerError::MetadataTooLarge { .. }
            | ServerError::Unauthorized
            | ServerError::Forbidden
            | ServerError::InvalidJoinToken
            | ServerError::InvalidRequest(_)
            | ServerError::TokenNotFound
            | ServerError::UnsupportedReportFormat
            | ServerError::ImpactRootNotFound
            | ServerError::ImpactRootAmbiguous { .. }
            | ServerError::ConflictUnknownInstance
            | ServerError::ChangeNotFound
            | ServerError::ChangeTouchNotFound { .. }
            | ServerError::ChangeTouchAmbiguous { .. }
            | ServerError::ChangeConflict { .. }
            | ServerError::ChangeNotOpen
            | ServerError::ChangeInvalidLease => {}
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
        if status == StatusCode::UNAUTHORIZED {
            response.headers_mut().insert(
                header::WWW_AUTHENTICATE,
                header::HeaderValue::from_static(WWW_AUTHENTICATE_BEARER),
            );
        }
        response
    }
}

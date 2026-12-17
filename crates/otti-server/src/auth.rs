//! Bearer-token authentication and caller scopes.

use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use otti_api::{ReporterId, TokenScope};
use otti_core::store::StoreError;

use crate::blocking::run_store_operation;
use crate::constant::{AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_SEPARATOR, JOIN_PATH};
use crate::error::ServerError;
use crate::state::AppState;

/// Capability and binding of an authenticated caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// Read queries: graph, nodes, impact and label checks.
    Read,
    /// Coordination changes.
    Write,
    /// Report ingestion bound to one reporter.
    Collect(ReporterId),
    /// Token, join-token and identity administration.
    Admin,
    /// Single-use join token, accepted only by `POST /v1/join`.
    Join,
}

/// An authenticated API caller, read from an `Authorization: Bearer <token>`
/// header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    /// ID of the token that authenticated the request.
    pub token_id: String,
    /// Capability granted by the token.
    pub scope: Scope,
}

impl Caller {
    /// Returns [`ServerError::Forbidden`] unless the caller has `required`.
    /// Admin covers write and read; write covers read.
    pub fn require_scope(&self, required: &Scope) -> Result<(), ServerError> {
        match (&self.scope, required) {
            (scope, required) if scope == required => Ok(()),
            (Scope::Admin, Scope::Write | Scope::Read) => Ok(()),
            (Scope::Write, Scope::Read) => Ok(()),
            _ => Err(ServerError::Forbidden),
        }
    }

    /// Returns the reporter a `collect` token is bound to, or
    /// [`ServerError::Forbidden`] for any other scope.
    pub fn require_collect_reporter(&self) -> Result<ReporterId, ServerError> {
        match &self.scope {
            Scope::Collect(reporter_id) => Ok(reporter_id.clone()),
            _ => Err(ServerError::Forbidden),
        }
    }

    /// Returns [`ServerError::InvalidJoinToken`] unless the caller holds a
    /// join token.
    pub fn require_join(&self) -> Result<(), ServerError> {
        if matches!(&self.scope, Scope::Join) {
            return Ok(());
        }
        Err(ServerError::InvalidJoinToken)
    }
}

fn convert_to_caller_scope(
    scope: TokenScope,
    reporter_id: Option<ReporterId>,
) -> Result<Scope, ServerError> {
    match (scope, reporter_id) {
        (TokenScope::Collect, Some(reporter_id)) => Ok(Scope::Collect(reporter_id)),
        (TokenScope::Collect, None) => Err(ServerError::Unauthorized),
        (TokenScope::Read, _) => Ok(Scope::Read),
        (TokenScope::Write, _) => Ok(Scope::Write),
        (TokenScope::Admin, _) => Ok(Scope::Admin),
        (TokenScope::Join, _) => Ok(Scope::Join),
    }
}

fn build_auth_error(is_join_request: bool) -> ServerError {
    if is_join_request {
        return ServerError::InvalidJoinToken;
    }
    ServerError::Unauthorized
}

impl FromRequestParts<AppState> for Caller {
    type Rejection = ServerError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let is_join_request = parts.uri.path() == JOIN_PATH;
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| build_auth_error(is_join_request))?;
        let (scheme, presented) = header
            .split_once(AUTHORIZATION_HEADER_SEPARATOR)
            .ok_or_else(|| build_auth_error(is_join_request))?;
        if !scheme.eq_ignore_ascii_case(AUTHORIZATION_BEARER_SCHEME) {
            return Err(build_auth_error(is_join_request));
        }
        if presented.is_empty() {
            return Err(build_auth_error(is_join_request));
        }
        let presented = presented.to_owned();
        let now = state.get_now();
        let result = run_store_operation(state.store.clone(), move |store| {
            store.authenticate_token(&presented, now)
        })
        .await;
        match result {
            Ok(authenticated) => {
                let scope =
                    convert_to_caller_scope(authenticated.scope, authenticated.reporter_id)?;
                Ok(Caller {
                    token_id: authenticated.id,
                    scope,
                })
            }
            Err(ServerError::Store(StoreError::TokenRejected(_))) => {
                Err(build_auth_error(is_join_request))
            }
            Err(error) => Err(error),
        }
    }
}

//! JSON body extractors returning RFC 9457 problems.

use axum::Json;
use axum::body::Bytes;
use axum::extract::{FromRequest, Request};
use serde::de::DeserializeOwned;

use crate::constant::PROBLEM_DETAIL_INVALID_BODY;
use crate::error::ServerError;

/// Extracts a required JSON body, turning parse errors into an
/// `invalid_request` problem.
pub struct ApiJson<Body>(pub Body);

impl<Body, State> FromRequest<State> for ApiJson<Body>
where
    Body: DeserializeOwned,
    State: Send + Sync,
{
    type Rejection = ServerError;

    async fn from_request(request: Request, state: &State) -> Result<Self, Self::Rejection> {
        match Json::<Body>::from_request(request, state).await {
            Ok(Json(body)) => Ok(ApiJson(body)),
            Err(_) => Err(ServerError::InvalidRequest(PROBLEM_DETAIL_INVALID_BODY)),
        }
    }
}

/// Extracts an optional JSON body: an empty body yields `None`, a non-empty
/// body must parse, and parse errors become an `invalid_request` problem.
pub struct OptionalApiJson<Body>(pub Option<Body>);

impl<Body, State> FromRequest<State> for OptionalApiJson<Body>
where
    Body: DeserializeOwned,
    State: Send + Sync,
{
    type Rejection = ServerError;

    async fn from_request(request: Request, state: &State) -> Result<Self, Self::Rejection> {
        let Ok(bytes) = Bytes::from_request(request, state).await else {
            return Err(ServerError::InvalidRequest(PROBLEM_DETAIL_INVALID_BODY));
        };
        if bytes.is_empty() {
            return Ok(OptionalApiJson(None));
        }
        match Json::<Body>::from_bytes(&bytes) {
            Ok(Json(body)) => Ok(OptionalApiJson(Some(body))),
            Err(_) => Err(ServerError::InvalidRequest(PROBLEM_DETAIL_INVALID_BODY)),
        }
    }
}

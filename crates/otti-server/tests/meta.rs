//! `GET /v1/meta` and the RFC 9457 problem fallback.

mod common;

use axum::http::Method;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use common::constant::{JSON_CONTENT_TYPE, UNKNOWN_ROUTE_PATH};
use common::{read_response, send_get_request, send_request};
use otti_api::constant::{
    API_VERSION, PROBLEM_CODE_METHOD_NOT_ALLOWED, PROBLEM_CODE_NOT_FOUND, PROBLEM_CONTENT_TYPE,
    PROBLEM_TYPE_DEFAULT,
};
use otti_api::{Meta, Problem};
use otti_server::constant::{META_PATH, SERVER_VERSION};

#[tokio::test]
async fn meta_returns_api_and_server_versions() {
    let response = send_get_request(META_PATH).await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers
            .get(CONTENT_TYPE)
            .expect("content type")
            .to_str()
            .expect("text header"),
        JSON_CONTENT_TYPE
    );
    let meta: Meta = serde_json::from_slice(&body).expect("meta JSON");
    assert_eq!(meta.api_version, API_VERSION);
    assert_eq!(meta.server_version, SERVER_VERSION);
}

#[tokio::test]
async fn unknown_route_returns_problem_details() {
    let response = send_get_request(UNKNOWN_ROUTE_PATH).await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        headers
            .get(CONTENT_TYPE)
            .expect("content type")
            .to_str()
            .expect("text header"),
        PROBLEM_CONTENT_TYPE
    );
    let problem: Problem = serde_json::from_slice(&body).expect("problem JSON");
    assert_eq!(problem.status, StatusCode::NOT_FOUND.as_u16());
    assert_eq!(problem.code, PROBLEM_CODE_NOT_FOUND);
    assert_eq!(problem.problem_type, PROBLEM_TYPE_DEFAULT);
    assert!(!problem.title.is_empty());
    assert!(!problem.detail.is_empty());
}

#[tokio::test]
async fn wrong_method_returns_problem_details() {
    let response = send_request(Method::POST, META_PATH).await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(
        headers
            .get(CONTENT_TYPE)
            .expect("content type")
            .to_str()
            .expect("text header"),
        PROBLEM_CONTENT_TYPE
    );
    let problem: Problem = serde_json::from_slice(&body).expect("problem JSON");
    assert_eq!(problem.status, StatusCode::METHOD_NOT_ALLOWED.as_u16());
    assert_eq!(problem.code, PROBLEM_CODE_METHOD_NOT_ALLOWED);
    assert_eq!(problem.problem_type, PROBLEM_TYPE_DEFAULT);
    assert!(!problem.title.is_empty());
    assert!(!problem.detail.is_empty());
}

//! Request bodies over the configured limit return a problem response.

mod common;

use std::path::PathBuf;

use axum::body::Body;
use axum::http::Method;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use common::constant::{OVERSIZED_REQUEST_BODY, TEST_STATE_DIRECTORY, TINY_MAX_REQUEST_BODY_BYTES};
use common::{
    assert_response_header, build_test_config, build_test_state_with_config, read_response,
    send_router_request,
};
use otti_api::Problem;
use otti_api::constant::{
    PROBLEM_CODE_PAYLOAD_TOO_LARGE, PROBLEM_CONTENT_TYPE, PROBLEM_TYPE_DEFAULT,
};
use otti_server::constant::{
    META_PATH, PROBLEM_DETAIL_PAYLOAD_TOO_LARGE, PROBLEM_TITLE_PAYLOAD_TOO_LARGE,
};
use otti_server::router::build_router;

#[tokio::test]
async fn oversized_body_returns_problem_details() {
    let mut config = build_test_config(PathBuf::from(TEST_STATE_DIRECTORY));
    config.max_request_body_bytes = TINY_MAX_REQUEST_BODY_BYTES;
    let router = build_router(build_test_state_with_config(config));
    let response = send_router_request(
        router,
        Method::POST,
        META_PATH,
        Body::from(OVERSIZED_REQUEST_BODY),
    )
    .await;
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_response_header(&headers, CONTENT_TYPE, PROBLEM_CONTENT_TYPE);
    let problem: Problem = serde_json::from_slice(&body).expect("problem JSON");
    assert_eq!(problem.status, StatusCode::PAYLOAD_TOO_LARGE.as_u16());
    assert_eq!(problem.code, PROBLEM_CODE_PAYLOAD_TOO_LARGE);
    assert_eq!(problem.problem_type, PROBLEM_TYPE_DEFAULT);
    assert_eq!(problem.title, PROBLEM_TITLE_PAYLOAD_TOO_LARGE);
    assert_eq!(problem.detail, PROBLEM_DETAIL_PAYLOAD_TOO_LARGE);
}

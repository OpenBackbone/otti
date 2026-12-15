//! Server errors render as RFC 9457 problem details.

mod common;

use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use common::read_response;
use otti_api::Problem;
use otti_api::constant::{PROBLEM_CODE_INTERNAL, PROBLEM_CONTENT_TYPE, PROBLEM_TYPE_DEFAULT};
use otti_core::store::StoreError;
use otti_server::constant::{PROBLEM_DETAIL_INTERNAL, PROBLEM_TITLE_INTERNAL};
use otti_server::error::ServerError;

#[tokio::test]
async fn store_error_renders_internal_problem() {
    let error = ServerError::Store(StoreError::Poisoned);
    assert_eq!(error.get_status(), StatusCode::INTERNAL_SERVER_ERROR);
    let response = error.into_response();
    let (status, headers, body) = read_response(response).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        headers
            .get(CONTENT_TYPE)
            .expect("content type")
            .to_str()
            .expect("text header"),
        PROBLEM_CONTENT_TYPE
    );
    let problem: Problem = serde_json::from_slice(&body).expect("problem JSON");
    assert_eq!(problem.status, StatusCode::INTERNAL_SERVER_ERROR.as_u16());
    assert_eq!(problem.code, PROBLEM_CODE_INTERNAL);
    assert_eq!(problem.problem_type, PROBLEM_TYPE_DEFAULT);
    assert_eq!(problem.title, PROBLEM_TITLE_INTERNAL);
    assert_eq!(problem.detail, PROBLEM_DETAIL_INTERNAL);
}

#[test]
fn blocking_task_error_renders_internal_problem() {
    let error = ServerError::BlockingTask(String::new());
    assert_eq!(error.get_status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(error.build_problem().code, PROBLEM_CODE_INTERNAL);
}

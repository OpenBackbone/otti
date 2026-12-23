//! Shared HTTP client helpers, error mapping displays and request behavior.

mod common;

use std::net::TcpListener;

use common::constant::*;
use otti_api::Meta;
use otti_api::constant::{
    API_VERSION, AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_NAME,
    AUTHORIZATION_HEADER_SEPARATOR, META_PATH, PROBLEM_CODE_UNAUTHORIZED, PROBLEM_TYPE_DEFAULT,
};
use otti_shared::constant::{
    API_INVALID_RESPONSE_JSON_PREFIX, API_REQUEST_FAILED_PREFIX, API_REQUEST_FAILED_SEPARATOR,
    API_RESPONSE_READ_FAILED_PREFIX, FALLBACK_PROBLEM_CODE, FALLBACK_PROBLEM_DETAIL_MAX_LENGTH,
    FALLBACK_PROBLEM_TITLE, HTTP_ERROR_MESSAGE_PREFIX, HTTP_ERROR_STATUS_SEPARATOR,
    HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE, HTTP_STATUS_CLIENT_ERROR_MIN, HTTP_STATUS_FORBIDDEN,
    HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE, HTTP_STATUS_SUCCESS_MIN, HTTP_STATUS_UNAUTHORIZED,
    PROBLEM_CODE_DETAIL_SEPARATOR,
};
use otti_shared::http::{
    HttpError, HttpStatusClass, build_bearer_authorization, build_endpoint_url,
    build_error_problem, build_fallback_problem, build_http_agent, build_redacted_url,
    build_request_failed_message, classify_http_status, is_success_status, parse_json_response,
    parse_problem, read_empty_success, read_json_success, read_response_body, send_get_request,
    send_get_request_with_optional_authorization, send_json_request,
};
use otti_test_support::constant::{
    FAKE_SERVER_BIND_ADDRESS, HTTP_GET_METHOD_PREFIX, HTTP_HEADER_TERMINATOR,
    HTTP_META_OK_RESPONSE, HTTP_POST_METHOD_PREFIX, HTTP_REDIRECT_LOCATION_PLACEHOLDER,
    HTTP_REDIRECT_RESPONSE_TEMPLATE, HTTP_SCHEME_PREFIX, HTTP_STATUS_INTERNAL_SERVER_ERROR,
    HTTP_STATUS_SERVICE_UNAVAILABLE, HTTP_STATUS_TEMPORARY_REDIRECT, HTTP_UNAUTHORIZED_RESPONSE,
    META_JSON, NOT_A_PROBLEM_LARGE_TEXT, NOT_A_PROBLEM_TEXT, PROBLEM_INTERNAL_JSON,
    PROBLEM_UNAUTHORIZED_JSON, TEST_URL_PASSWORD, TEST_URL_USERNAME,
};
use otti_test_support::{ScriptedHttpServer, assert_bearer_authorization};
use url::Url;

fn build_url_with_credentials() -> Url {
    let mut url = Url::parse(TEST_SERVER_URL).expect("server URL");
    url.set_username(TEST_URL_USERNAME).expect("set username");
    url.set_password(Some(TEST_URL_PASSWORD))
        .expect("set password");
    url
}

#[test]
fn endpoint_url_preserves_base_path_and_drops_query_and_fragment() {
    let server_url =
        Url::parse(TEST_SERVER_URL_WITH_QUERY_AND_FRAGMENT).expect("server URL with query");
    let url = build_endpoint_url(&server_url, META_PATH);
    let expected_path = [TEST_SERVER_BASE_PATH, META_PATH].concat();
    assert_eq!(url.path(), expected_path.as_str());
    assert_eq!(url.query(), None);
    assert_eq!(url.fragment(), None);
}

#[test]
fn bearer_authorization_combines_scheme_and_token() {
    let expected = [
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        TEST_BEARER_TOKEN,
    ]
    .concat();
    assert_eq!(build_bearer_authorization(TEST_BEARER_TOKEN), expected);
}

#[test]
fn redacted_url_removes_credentials() {
    let url = build_url_with_credentials();
    assert_eq!(build_redacted_url(&url), TEST_SERVER_URL);
}

#[test]
fn request_failure_message_redacts_credentials() {
    let url = build_url_with_credentials();
    let message = build_request_failed_message(&url, &TEST_REQUEST_FAILURE_MESSAGE);
    let expected = [
        API_REQUEST_FAILED_PREFIX,
        TEST_SERVER_URL,
        API_REQUEST_FAILED_SEPARATOR,
        TEST_REQUEST_FAILURE_MESSAGE,
    ]
    .concat();
    assert_eq!(message, expected);
    assert!(!message.contains(TEST_URL_USERNAME));
    assert!(!message.contains(TEST_URL_PASSWORD));
}

#[test]
fn success_status_covers_the_2xx_range() {
    assert!(!is_success_status(HTTP_STATUS_SUCCESS_MIN - 1));
    assert!(is_success_status(HTTP_STATUS_SUCCESS_MIN));
    assert!(is_success_status(HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE - 1));
    assert!(!is_success_status(HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE));
}

#[test]
fn classifies_http_statuses() {
    assert_eq!(
        classify_http_status(HTTP_STATUS_SUCCESS_MIN),
        HttpStatusClass::Success
    );
    assert_eq!(
        classify_http_status(HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE - 1),
        HttpStatusClass::Success
    );
    assert_eq!(
        classify_http_status(HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE),
        HttpStatusClass::ServerError
    );
    assert_eq!(
        classify_http_status(HTTP_STATUS_UNAUTHORIZED),
        HttpStatusClass::Authentication
    );
    assert_eq!(
        classify_http_status(HTTP_STATUS_FORBIDDEN),
        HttpStatusClass::Authentication
    );
    assert_eq!(
        classify_http_status(HTTP_STATUS_CLIENT_ERROR_MIN),
        HttpStatusClass::ClientError
    );
    assert_eq!(
        classify_http_status(HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE - 1),
        HttpStatusClass::ClientError
    );
    assert_eq!(
        classify_http_status(HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE),
        HttpStatusClass::ServerError
    );
    assert_eq!(
        classify_http_status(HTTP_STATUS_TEMPORARY_REDIRECT),
        HttpStatusClass::ServerError
    );
}

#[test]
fn parses_problem_body_and_rejects_other_text() {
    let problem = parse_problem(PROBLEM_UNAUTHORIZED_JSON).expect("problem body");
    assert_eq!(problem.status, HTTP_STATUS_UNAUTHORIZED);
    assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
    assert!(parse_problem(NOT_A_PROBLEM_TEXT).is_none());
}

#[test]
fn parse_json_response_decodes_meta() {
    let meta: Meta = parse_json_response(META_JSON).expect("meta response");
    assert_eq!(meta.api_version, API_VERSION);
    assert_eq!(meta.server_version, TEST_META_SERVER_VERSION);
}

#[test]
fn parse_json_response_wraps_invalid_json() {
    let expected_error =
        serde_json::from_str::<Meta>(NOT_A_PROBLEM_TEXT).expect_err("invalid JSON fixture");
    let expected_message = expected_error.to_string();
    let error = parse_json_response::<Meta>(NOT_A_PROBLEM_TEXT).expect_err("invalid response");
    match &error {
        HttpError::InvalidResponse { message } => assert_eq!(message, &expected_message),
        other => panic!("expected invalid response, got {other:?}"),
    }
    let expected_display = [API_INVALID_RESPONSE_JSON_PREFIX, expected_message.as_str()].concat();
    assert_eq!(error.to_string(), expected_display);
}

#[test]
fn fallback_problem_trims_and_truncates_detail() {
    let trimmed = build_fallback_problem(HTTP_STATUS_SERVICE_UNAVAILABLE, NOT_A_PROBLEM_TEXT);
    assert_eq!(trimmed.problem_type, PROBLEM_TYPE_DEFAULT);
    assert_eq!(trimmed.title, FALLBACK_PROBLEM_TITLE);
    assert_eq!(trimmed.status, HTTP_STATUS_SERVICE_UNAVAILABLE);
    assert_eq!(trimmed.detail, NOT_A_PROBLEM_TEXT.trim());
    assert_eq!(trimmed.code, FALLBACK_PROBLEM_CODE);
    assert!(trimmed.candidates.is_empty());
    assert!(trimmed.conflicts.is_empty());

    let truncated =
        build_fallback_problem(HTTP_STATUS_SERVICE_UNAVAILABLE, NOT_A_PROBLEM_LARGE_TEXT);
    assert_eq!(
        truncated.detail.chars().count(),
        FALLBACK_PROBLEM_DETAIL_MAX_LENGTH
    );
    assert!(
        NOT_A_PROBLEM_LARGE_TEXT
            .trim()
            .starts_with(&truncated.detail)
    );
}

#[test]
fn build_error_problem_parses_problem_or_uses_fallback() {
    let parsed = build_error_problem(HTTP_STATUS_SERVICE_UNAVAILABLE, PROBLEM_INTERNAL_JSON);
    let expected = parse_problem(PROBLEM_INTERNAL_JSON).expect("problem fixture");
    assert_eq!(parsed, expected);
    assert_eq!(parsed.status, HTTP_STATUS_INTERNAL_SERVER_ERROR);

    let fallback = build_error_problem(HTTP_STATUS_SERVICE_UNAVAILABLE, NOT_A_PROBLEM_TEXT);
    assert_eq!(fallback.status, HTTP_STATUS_SERVICE_UNAVAILABLE);
    assert_eq!(fallback.title, FALLBACK_PROBLEM_TITLE);
    assert_eq!(fallback.code, FALLBACK_PROBLEM_CODE);
    assert_eq!(fallback.detail, NOT_A_PROBLEM_TEXT.trim());
}

#[test]
fn http_error_display_matches_error_prefixes() {
    let read_error = HttpError::ResponseReadFailed {
        message: TEST_RESPONSE_READ_MESSAGE.to_owned(),
    };
    assert_eq!(
        read_error.to_string(),
        [API_RESPONSE_READ_FAILED_PREFIX, TEST_RESPONSE_READ_MESSAGE].concat()
    );

    let invalid_error = HttpError::InvalidResponse {
        message: TEST_INVALID_JSON_MESSAGE.to_owned(),
    };
    assert_eq!(
        invalid_error.to_string(),
        [API_INVALID_RESPONSE_JSON_PREFIX, TEST_INVALID_JSON_MESSAGE].concat()
    );

    let problem = build_fallback_problem(HTTP_STATUS_SERVICE_UNAVAILABLE, NOT_A_PROBLEM_TEXT);
    let status_text = problem.status.to_string();
    let expected = [
        HTTP_ERROR_MESSAGE_PREFIX,
        status_text.as_str(),
        HTTP_ERROR_STATUS_SEPARATOR,
        problem.code.as_str(),
        PROBLEM_CODE_DETAIL_SEPARATOR,
        problem.detail.as_str(),
    ]
    .concat();
    let problem_error = HttpError::Problem {
        status: problem.status,
        problem: Box::new(problem),
    };
    assert_eq!(problem_error.to_string(), expected);
}

#[test]
fn get_request_sends_bearer_authorization_and_reads_response_body() {
    let server = ScriptedHttpServer::start(vec![HTTP_META_OK_RESPONSE.to_vec()]);
    let agent = build_http_agent(TEST_USER_AGENT);
    let url = build_endpoint_url(&server.get_url(), META_PATH);
    let mut response = send_get_request(&agent, &url, TEST_BEARER_TOKEN).expect("GET request");
    assert_eq!(response.status().as_u16(), HTTP_STATUS_SUCCESS_MIN);
    let body = read_response_body(&mut response).expect("response body");
    assert_eq!(body, META_JSON);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].starts_with(HTTP_GET_METHOD_PREFIX));
    assert!(requests[0].contains(META_PATH));
    assert_bearer_authorization(&requests[0], TEST_BEARER_TOKEN);
    assert!(requests[0].contains(TEST_USER_AGENT));
}

#[test]
fn get_request_without_authorization_omits_auth_header() {
    let server = ScriptedHttpServer::start(vec![HTTP_META_OK_RESPONSE.to_vec()]);
    let agent = build_http_agent(TEST_USER_AGENT);
    let url = build_endpoint_url(&server.get_url(), META_PATH);
    let response = send_get_request_with_optional_authorization(&agent, &url, None)
        .expect("unauthenticated GET request");
    let meta: Meta = read_json_success(response).expect("meta response");
    assert_eq!(meta.api_version, API_VERSION);
    assert_eq!(meta.server_version, TEST_META_SERVER_VERSION);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert!(!requests[0].contains(AUTHORIZATION_HEADER_NAME));
}

#[test]
fn json_request_posts_json_with_bearer_authorization() {
    let server = ScriptedHttpServer::start(vec![HTTP_META_OK_RESPONSE.to_vec()]);
    let agent = build_http_agent(TEST_USER_AGENT);
    let url = build_endpoint_url(&server.get_url(), META_PATH);
    let request_body: serde_json::Value =
        serde_json::from_str(REQUEST_BODY_JSON).expect("request JSON fixture");
    let response = send_json_request(&agent, &url, TEST_BEARER_TOKEN, &request_body)
        .expect("JSON POST request");
    let meta: Meta = read_json_success(response).expect("meta response");
    assert_eq!(meta.api_version, API_VERSION);
    assert_eq!(meta.server_version, TEST_META_SERVER_VERSION);

    let requests = server.get_requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].starts_with(HTTP_POST_METHOD_PREFIX));
    assert_bearer_authorization(&requests[0], TEST_BEARER_TOKEN);
    let terminator =
        std::str::from_utf8(HTTP_HEADER_TERMINATOR).expect("header terminator is UTF-8");
    let body = requests[0]
        .split_once(terminator)
        .map(|(_, body)| body)
        .expect("request has body");
    let actual_body: serde_json::Value = serde_json::from_str(body).expect("request body JSON");
    assert_eq!(actual_body, request_body);
}

#[test]
fn read_json_success_reports_problem_for_non_success_status() {
    let server = ScriptedHttpServer::start(vec![HTTP_UNAUTHORIZED_RESPONSE.to_vec()]);
    let agent = build_http_agent(TEST_USER_AGENT);
    let url = build_endpoint_url(&server.get_url(), META_PATH);
    let response = send_get_request(&agent, &url, TEST_BEARER_TOKEN).expect("GET response");
    let error = read_json_success::<Meta>(response).expect_err("unauthorized response");
    match error {
        HttpError::Problem { status, problem } => {
            assert_eq!(status, HTTP_STATUS_UNAUTHORIZED);
            assert_eq!(problem.status, HTTP_STATUS_UNAUTHORIZED);
            assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
        }
        other => panic!("expected problem error, got {other:?}"),
    }
}

#[test]
fn read_json_success_falls_back_for_non_problem_body() {
    let server = ScriptedHttpServer::start(vec![HTTP_NOT_A_PROBLEM_RESPONSE.to_vec()]);
    let agent = build_http_agent(TEST_USER_AGENT);
    let url = build_endpoint_url(&server.get_url(), META_PATH);
    let response = send_get_request(&agent, &url, TEST_BEARER_TOKEN).expect("GET response");
    let error = read_json_success::<Meta>(response).expect_err("service unavailable");
    match error {
        HttpError::Problem { status, problem } => {
            assert_eq!(status, HTTP_STATUS_SERVICE_UNAVAILABLE);
            assert_eq!(problem.status, HTTP_STATUS_SERVICE_UNAVAILABLE);
            assert_eq!(problem.title, FALLBACK_PROBLEM_TITLE);
            assert_eq!(problem.code, FALLBACK_PROBLEM_CODE);
            assert_eq!(problem.detail, NOT_A_PROBLEM_TEXT.trim());
        }
        other => panic!("expected fallback problem, got {other:?}"),
    }
}

#[test]
fn read_empty_success_checks_status_without_requiring_a_body() {
    let server = ScriptedHttpServer::start(vec![
        HTTP_EMPTY_OK_RESPONSE.to_vec(),
        HTTP_UNAUTHORIZED_RESPONSE.to_vec(),
    ]);
    let agent = build_http_agent(TEST_USER_AGENT);
    let url = build_endpoint_url(&server.get_url(), META_PATH);

    let response = send_get_request(&agent, &url, TEST_BEARER_TOKEN).expect("success response");
    read_empty_success(response).expect("empty success");

    let response = send_get_request(&agent, &url, TEST_BEARER_TOKEN).expect("error response");
    let error = read_empty_success(response).expect_err("unauthorized response");
    match error {
        HttpError::Problem { status, problem } => {
            assert_eq!(status, HTTP_STATUS_UNAUTHORIZED);
            assert_eq!(problem.status, HTTP_STATUS_UNAUTHORIZED);
            assert_eq!(problem.code, PROBLEM_CODE_UNAUTHORIZED);
        }
        other => panic!("expected problem error, got {other:?}"),
    }
    assert_eq!(server.get_requests().len(), 2);
}

#[test]
fn connection_failure_redacts_url_credentials() {
    let listener = TcpListener::bind(FAKE_SERVER_BIND_ADDRESS).expect("bind unused port");
    let address = listener.local_addr().expect("unused port address");
    drop(listener);
    let address_text = address.to_string();
    let mut url =
        Url::parse(&[HTTP_SCHEME_PREFIX, address_text.as_str()].concat()).expect("server URL");
    url.set_username(TEST_URL_USERNAME).expect("set username");
    url.set_password(Some(TEST_URL_PASSWORD))
        .expect("set password");
    let agent = build_http_agent(TEST_USER_AGENT);
    let error = send_get_request(&agent, &url, TEST_BEARER_TOKEN).expect_err("connection failure");
    match error {
        HttpError::RequestFailed { message } => {
            assert!(!message.contains(TEST_URL_USERNAME));
            assert!(!message.contains(TEST_URL_PASSWORD));
            let redacted = build_redacted_url(&url);
            let expected_prefix = [
                API_REQUEST_FAILED_PREFIX,
                redacted.as_str(),
                API_REQUEST_FAILED_SEPARATOR,
            ]
            .concat();
            assert!(message.starts_with(&expected_prefix));
        }
        other => panic!("expected request failure, got {other:?}"),
    }
}

#[test]
fn http_agent_does_not_follow_redirects() {
    let target_server = ScriptedHttpServer::start(vec![HTTP_META_OK_RESPONSE.to_vec()]);
    let target_url = target_server.get_url().to_string();
    let redirect_response = HTTP_REDIRECT_RESPONSE_TEMPLATE
        .replace(HTTP_REDIRECT_LOCATION_PLACEHOLDER, &target_url)
        .into_bytes();
    let redirect_server = ScriptedHttpServer::start(vec![redirect_response]);
    let agent = build_http_agent(TEST_USER_AGENT);
    let url = build_endpoint_url(&redirect_server.get_url(), META_PATH);
    let response = send_get_request(&agent, &url, TEST_BEARER_TOKEN).expect("redirect response");
    assert_eq!(response.status().as_u16(), HTTP_STATUS_TEMPORARY_REDIRECT);
    let error = read_json_success::<Meta>(response).expect_err("redirect not followed");
    match error {
        HttpError::Problem { status, problem } => {
            assert_eq!(status, HTTP_STATUS_TEMPORARY_REDIRECT);
            assert_eq!(problem.status, HTTP_STATUS_TEMPORARY_REDIRECT);
            assert_eq!(problem.code, FALLBACK_PROBLEM_CODE);
        }
        other => panic!("expected redirect problem, got {other:?}"),
    }
    assert_eq!(redirect_server.get_requests().len(), 1);
    assert_bearer_authorization(&redirect_server.get_requests()[0], TEST_BEARER_TOKEN);
    assert!(target_server.get_requests().is_empty());
}

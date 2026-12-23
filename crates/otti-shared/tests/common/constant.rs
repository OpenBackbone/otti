#![allow(dead_code)]

//! Files and values the shared HTTP client tests use.

/// Unauthorized RFC 9457 problem fixture.
pub const PROBLEM_UNAUTHORIZED_JSON: &str = include_str!("../data/problem_unauthorized.json");
/// Internal server error RFC 9457 problem fixture.
pub const PROBLEM_INTERNAL_JSON: &str = include_str!("../data/problem_internal.json");
/// Body text that is not an RFC 9457 problem.
pub const NOT_A_PROBLEM_TEXT: &str = include_str!("../data/not_a_problem.txt");
/// Large body text that is not an RFC 9457 problem.
pub const NOT_A_PROBLEM_LARGE_TEXT: &str = include_str!("../data/not_a_problem_large.txt");
/// Metadata response body fixture.
pub const META_JSON: &str = include_str!("../data/meta.json");
/// JSON request body fixture sent by the POST tests.
pub const REQUEST_BODY_JSON: &str = include_str!("../data/request_body.json");

/// Raw HTTP response fixture for a successful metadata reply.
pub const HTTP_META_OK_RESPONSE: &[u8] = include_bytes!("../data/http_meta_ok.txt");
/// Raw HTTP response fixture for an unauthorized problem.
pub const HTTP_UNAUTHORIZED_RESPONSE: &[u8] = include_bytes!("../data/http_unauthorized.txt");
/// Raw HTTP response fixture for a non-problem server failure.
pub const HTTP_NOT_A_PROBLEM_RESPONSE: &[u8] = include_bytes!("../data/http_not_a_problem.txt");
/// Raw HTTP response fixture with an empty success body.
pub const HTTP_EMPTY_OK_RESPONSE: &[u8] = include_bytes!("../data/http_empty_ok.txt");
/// Redirect response template carrying the target location placeholder.
pub const HTTP_REDIRECT_RESPONSE_TEMPLATE: &str = include_str!("../data/http_redirect.txt");
/// Placeholder replaced with the redirect target URL in the redirect fixture.
pub const HTTP_REDIRECT_LOCATION_PLACEHOLDER: &str = "{{LOCATION}}";

/// Base URL used by URL helper tests.
pub const TEST_SERVER_URL: &str = "https://otti.example.test/otti/base";
/// Base URL with query and fragment used by endpoint URL tests.
pub const TEST_SERVER_URL_WITH_QUERY_AND_FRAGMENT: &str =
    "https://otti.example.test/otti/base?ignored=true#fragment";
/// Path expected when joining the test server base path and metadata path.
pub const TEST_SERVER_BASE_PATH: &str = "/otti/base";
/// Synthetic bearer token used by request tests.
pub const TEST_BEARER_TOKEN: &str = "test-bearer-token";
/// User agent passed to the shared agent builder.
pub const TEST_USER_AGENT: &str = "otti-shared-test/1.0";
/// Synthetic URL username used for redaction tests.
pub const TEST_URL_USERNAME: &str = "synthetic-user";
/// Synthetic URL password used for redaction tests.
pub const TEST_URL_PASSWORD: &str = "synthetic-password";
/// Synthetic request failure reason used by message tests.
pub const TEST_REQUEST_FAILURE_MESSAGE: &str = "synthetic connection failure";
/// Synthetic response read failure text used by display tests.
pub const TEST_RESPONSE_READ_MESSAGE: &str = "synthetic read failure";
/// Synthetic invalid JSON error text used by display tests.
pub const TEST_INVALID_JSON_MESSAGE: &str = "synthetic JSON failure";
/// Server version expected from the metadata fixture.
pub const TEST_META_SERVER_VERSION: &str = "0.4.1";

/// Prefix of a GET request line in the scripted server's raw request log.
pub const TEST_HTTP_GET_METHOD_PREFIX: &str = "GET ";
/// Prefix of a POST request line in the scripted server's raw request log.
pub const TEST_HTTP_POST_METHOD_PREFIX: &str = "POST ";

/// HTTP status code of a temporary redirect.
pub const TEST_HTTP_STATUS_TEMPORARY_REDIRECT: u16 = 307;
/// HTTP status code of an internal server error.
pub const TEST_HTTP_STATUS_INTERNAL_SERVER_ERROR: u16 = 500;
/// HTTP status code of a service unavailable error.
pub const TEST_HTTP_STATUS_SERVICE_UNAVAILABLE: u16 = 503;

#![allow(dead_code)]

//! Files and values used only by the shared HTTP client tests.

/// JSON request body fixture sent by the POST tests.
pub const REQUEST_BODY_JSON: &str = include_str!("../data/request_body.json");

/// Raw HTTP response fixture for a non-problem server failure.
pub const HTTP_NOT_A_PROBLEM_RESPONSE: &[u8] = include_bytes!("../data/http_not_a_problem.txt");
/// Raw HTTP response fixture with an empty success body.
pub const HTTP_EMPTY_OK_RESPONSE: &[u8] = include_bytes!("../data/http_empty_ok.txt");

macro_rules! test_server_base_path {
    () => {
        "/otti/base"
    };
}

/// Path expected when joining the test server base path and metadata path.
pub const TEST_SERVER_BASE_PATH: &str = test_server_base_path!();
/// Base URL used by URL helper tests.
pub const TEST_SERVER_URL: &str = concat!("https://otti.example.test", test_server_base_path!());
/// Base URL with query and fragment used by endpoint URL tests.
pub const TEST_SERVER_URL_WITH_QUERY_AND_FRAGMENT: &str = concat!(
    "https://otti.example.test",
    test_server_base_path!(),
    "?ignored=true#fragment"
);
/// Synthetic bearer token used by request tests.
pub const TEST_BEARER_TOKEN: &str = "test-bearer-token";
/// User agent passed to the shared agent builder.
pub const TEST_USER_AGENT: &str = "otti-shared-test/1.0";
/// Synthetic request failure reason used by message tests.
pub const TEST_REQUEST_FAILURE_MESSAGE: &str = "synthetic connection failure";
/// Synthetic response read failure text used by display tests.
pub const TEST_RESPONSE_READ_MESSAGE: &str = "synthetic read failure";
/// Synthetic invalid JSON error text used by display tests.
pub const TEST_INVALID_JSON_MESSAGE: &str = "synthetic JSON failure";
/// Server version expected from the metadata fixture.
pub const TEST_META_SERVER_VERSION: &str = "0.4.1";

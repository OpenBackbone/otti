//! Files and values used by the shared integration tests.

/// JSON request body fixture sent by the POST tests.
pub const REQUEST_BODY_JSON: &str = include_str!("../data/request_body.json");

/// Raw HTTP response fixture for a non-problem server failure.
pub const HTTP_NOT_A_PROBLEM_RESPONSE: &[u8] = include_bytes!("../data/http_not_a_problem.txt");
/// Raw HTTP response fixture with an empty success body.
pub const HTTP_EMPTY_OK_RESPONSE: &[u8] = include_bytes!("../data/http_empty_ok.txt");

/// Path expected when joining the test server base path and metadata path.
pub const TEST_SERVER_BASE_PATH: &str = "/otti/base";
/// Query string used by endpoint URL tests.
pub const TEST_SERVER_QUERY: &str = "ignored=true";
/// Fragment used by endpoint URL tests.
pub const TEST_SERVER_FRAGMENT: &str = "fragment";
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

/// File contents written by the private file tests.
pub const PRIVATE_FILE_TEST_CONTENTS: &str = "private test contents";
/// Replacement contents written by the private file tests.
pub const PRIVATE_FILE_REPLACEMENT_CONTENTS: &str = "replacement contents";
/// File name used by the private file tests.
pub const PRIVATE_FILE_TEST_NAME: &str = "state.txt";
/// Root directory path used by private file tests.
pub const ROOT_DIRECTORY_PATH: &str = "/";
/// Nested state directory path created by the `CreateOnly` test.
pub const NESTED_STATE_DIRECTORY_PATH: &str = "nested/state";
/// Existing directory name used by directory mode tests.
pub const EXISTING_DIRECTORY_NAME: &str = "existing";
/// Parent directory name created by the `Enforce` test.
pub const PARENT_DIRECTORY_NAME: &str = "parent";
/// State directory path with a missing parent used by the `EnforceNoLink` test.
pub const MISSING_PARENT_STATE_DIRECTORY_PATH: &str = "missing/state";
/// Empty token file contents rejected as empty.
pub const EMPTY_TOKEN_FILE_CONTENTS: &str = "";
/// Surrounding whitespace trimmed from a token file.
pub const TOKEN_FILE_SURROUNDING_WHITESPACE: &str = "\n \t";

/// Uppercase 32-character hex value rejected as a persisted identity.
pub const UPPERCASE_MACHINE_ID: &str = "0123456789ABCDEF0123456789ABCDEF";
/// Short lowercase hex value rejected as a persisted identity.
pub const SHORT_MACHINE_ID: &str = "0123456789abcdef";
/// Non-hex 32-character value rejected as a persisted identity.
pub const NON_HEX_MACHINE_ID: &str = "0123456789abcdef0123456789abcdeg";
/// Identity path with no parent directory.
pub const IDENTITY_PATH_WITHOUT_PARENT: &str = "";
/// Binary fixture that is not valid UTF-8.
pub const INVALID_UTF8_IDENTITY: &[u8] = include_bytes!("../data/identity_invalid_utf8");

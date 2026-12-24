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

/// Uppercase 32-character hex identity rejected as invalid.
pub const UPPERCASE_HEX_IDENTITY: &str = "0123456789ABCDEF0123456789ABCDEF";
/// Short lowercase hex identity rejected as invalid.
pub const SHORT_HEX_IDENTITY: &str = "0123456789abcdef";
/// Non-hex 32-character identity rejected as invalid.
pub const NON_HEX_IDENTITY: &str = "0123456789abcdef0123456789abcdeg";
/// Identity path with no parent directory.
pub const IDENTITY_PATH_WITHOUT_PARENT: &str = "";
/// Binary fixture that is not valid UTF-8.
pub const INVALID_UTF8_IDENTITY: &[u8] = include_bytes!("../data/identity_invalid_utf8");

/// Plain query component text.
pub const QUERY_COMPONENT_PLAIN: &str = "plain";
/// Query component with an uppercase percent-encoded slash.
pub const QUERY_COMPONENT_ENCODED_PATH: &str = "shared%2Fpath";
/// Query component with a lowercase percent-encoded slash.
pub const QUERY_COMPONENT_ENCODED_LOWER_PATH: &str = "shared%2fpath";
/// Decoded value of the percent-encoded slash query component.
pub const QUERY_COMPONENT_DECODED_PATH: &str = "shared/path";
/// Query component with a plus-encoded space.
pub const QUERY_COMPONENT_ENCODED_SPACE: &str = "shared+space";
/// Decoded value of the plus-encoded space query component.
pub const QUERY_COMPONENT_DECODED_SPACE: &str = "shared space";
/// Query component with a percent-encoded plus sign.
pub const QUERY_COMPONENT_ENCODED_PLUS: &str = "%2B";
/// Decoded value of the percent-encoded plus query component.
pub const QUERY_COMPONENT_DECODED_PLUS: &str = "+";
/// Query component with a percent-encoded UTF-8 character.
pub const QUERY_COMPONENT_ENCODED_UTF8: &str = "caf%C3%A9";
/// Decoded value of the percent-encoded UTF-8 query component.
pub const QUERY_COMPONENT_DECODED_UTF8: &str = "café";
/// Query components that cannot be decoded.
pub const QUERY_COMPONENT_INVALID_INPUTS: [&str; 4] = ["%", "%4", "%ZZ", "%FF"];

/// Pair key used by query pair splitting tests.
pub const QUERY_PAIR_KEY: &str = "key";
/// Pair value used by query pair splitting tests.
pub const QUERY_PAIR_VALUE: &str = "value";
/// Query pair with a key and value.
pub const QUERY_PAIR_KEY_VALUE: &str = "key=value";
/// Query pair with a key and an empty value.
pub const QUERY_PAIR_EMPTY_VALUE: &str = "key=";
/// Query pair whose value contains the key-value separator.
pub const QUERY_PAIR_KEY_WITH_SEPARATOR_IN_VALUE: &str = "key=a=b";
/// Value part of [`QUERY_PAIR_KEY_WITH_SEPARATOR_IN_VALUE`].
pub const QUERY_PAIR_VALUE_WITH_SEPARATOR: &str = "a=b";

/// Valid label key used by metadata validation tests.
pub const VALID_LABEL_KEY: &str = "io.otti.shared";
/// Label value used by metadata validation tests.
pub const METADATA_LABEL_VALUE: &str = "shared-label";
/// First invalid label key in sorted key order.
pub const INVALID_LABEL_KEY: &str = "shared.invalid.a";
/// Second invalid label key in sorted key order.
pub const SECOND_INVALID_LABEL_KEY: &str = "shared.invalid.z";
/// Valid metadata key used by metadata parsing tests.
pub const METADATA_KEY: &str = "shared-key";
/// Second valid metadata key used by metadata parsing tests.
pub const SECOND_METADATA_KEY: &str = "shared-second";
/// Metadata value used by metadata parsing tests.
pub const METADATA_VALUE: &str = "shared value";
/// Second metadata value used by metadata parsing tests.
pub const SECOND_METADATA_VALUE: &str = "second value";
/// Metadata value containing the key-value separator.
pub const METADATA_EQUALS_VALUE: &str = "shared=value";
/// Whitespace-only metadata text accepted as a value and rejected as a key.
pub const WHITESPACE_METADATA_TEXT: &str = "\t  ";
/// Valid `--metadata` argument.
pub const METADATA_ARGUMENT: &str = "shared-key=shared value";
/// Valid `--metadata` argument whose value contains the key-value separator.
pub const METADATA_EQUALS_ARGUMENT: &str = "shared-key=shared=value";
/// Second valid `--metadata` argument.
pub const SECOND_METADATA_ARGUMENT: &str = "shared-second=second value";
/// Valid `--metadata` argument with a whitespace-only value.
pub const METADATA_WHITESPACE_VALUE_ARGUMENT: &str = "shared-key=\t  ";
/// Argument repeating the metadata key of [`METADATA_ARGUMENT`].
pub const DUPLICATE_METADATA_ARGUMENT: &str = "shared-key=other value";
/// Malformed `--metadata` argument with no key-value separator.
pub const METADATA_ARGUMENT_WITHOUT_SEPARATOR: &str = "shared-key-without-separator";
/// Malformed `--metadata` argument with an empty key.
pub const METADATA_ARGUMENT_EMPTY_KEY: &str = "=shared value";
/// Malformed `--metadata` argument with an empty value.
pub const METADATA_ARGUMENT_EMPTY_VALUE: &str = "shared-key=";
/// Malformed `--metadata` argument with a whitespace-only key.
pub const METADATA_ARGUMENT_WHITESPACE_KEY: &str = "\t  =shared value";
/// Malformed `--metadata` arguments rejected by parsing.
pub const INVALID_METADATA_ARGUMENTS: [&str; 4] = [
    METADATA_ARGUMENT_WITHOUT_SEPARATOR,
    METADATA_ARGUMENT_EMPTY_KEY,
    METADATA_ARGUMENT_EMPTY_VALUE,
    METADATA_ARGUMENT_WHITESPACE_KEY,
];
/// Decoded value of the percent-encoded metadata query value.
pub const METADATA_PATH_VALUE: &str = "shared/value";
/// Raw query with a percent-encoded metadata key and plus-encoded value.
pub const METADATA_ENCODED_KEY_QUERY: &str = "metadata%2Eshared-key=shared+value";
/// Raw query with a percent-encoded metadata value.
pub const METADATA_ENCODED_VALUE_QUERY: &str = "metadata.shared-key=shared%2Fvalue";
/// Raw query with a non-metadata parameter and two metadata filters.
pub const METADATA_MIXED_QUERY: &str =
    "query=shared&metadata.shared-key=shared+value&metadata.shared-second=second+value";
/// Raw query with only a non-metadata parameter.
pub const METADATA_NON_FILTER_QUERY: &str = "query=shared";
/// Raw query with a malformed metadata filter value.
pub const METADATA_MALFORMED_VALUE_QUERY: &str = "metadata.shared-key=%FF";
/// Raw query with a malformed key that starts with the metadata prefix.
pub const METADATA_MALFORMED_PREFIXED_KEY_QUERY: &str = "metadata.shared%ZZ=value";
/// Raw query with a malformed non-metadata key.
pub const METADATA_MALFORMED_QUERY_KEY: &str = "other%ZZ=value";
/// Raw query with a malformed percent-encoded metadata prefix.
pub const METADATA_MALFORMED_ENCODED_PREFIX_QUERY: &str = "metadata%2Eshared%ZZ=value";
/// Raw query with an empty metadata filter key.
pub const METADATA_EMPTY_KEY_QUERY: &str = "metadata.=shared";
/// Raw query with a whitespace-only metadata filter key.
pub const METADATA_WHITESPACE_KEY_QUERY: &str = "metadata.%20%20=shared";
/// Raw query with an empty metadata filter value.
pub const METADATA_EMPTY_VALUE_QUERY: &str = "metadata.shared-key=";
/// Raw query repeating the same metadata filter key.
pub const METADATA_DUPLICATE_QUERY: &str = "metadata.shared-key=one&metadata.shared-key=two";

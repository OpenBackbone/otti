//! Constants shared by integration tests.

/// Bind address of the scripted test HTTP server.
pub const FAKE_SERVER_BIND_ADDRESS: &str = "127.0.0.1:0";
/// Prefix of an HTTP URL in test helpers.
pub const HTTP_SCHEME_PREFIX: &str = "http://";
/// Terminator of HTTP request headers.
pub const HTTP_HEADER_TERMINATOR: &[u8] = b"\r\n\r\n";
/// Lowercase prefix of the HTTP Content-Length request header.
pub const HTTP_CONTENT_LENGTH_HEADER_PREFIX: &str = "content-length:";
/// Separator between an HTTP header name and its value.
pub const HTTP_HEADER_NAME_VALUE_SEPARATOR: &str = ": ";
/// Read timeout of the scripted test HTTP server, in milliseconds.
pub const HTTP_READ_TIMEOUT_MILLISECONDS: u64 = 500;
/// Poll interval of the scripted test HTTP server's nonblocking accept loop.
pub const SERVER_POLL_INTERVAL_MILLISECONDS: u64 = 2;
/// Buffer size for reading test HTTP requests, in bytes.
pub const HTTP_READ_BUFFER_BYTES: usize = 4096;
/// Server URL whose scheme is not HTTP or HTTPS.
pub const UNSUPPORTED_SERVER_URL: &str = "ftp://otti.example.test";
/// Synthetic HTTPS server URL used by tests.
pub const SYNTHETIC_SERVER_URL: &str = "https://otti.example.test";
/// Existing directory mode preserved by directory policy tests.
pub const EXISTING_DIRECTORY_MODE: u32 = 0o755;
/// Owner-only private file mode with execute, which private readers accept.
pub const OWNER_EXECUTE_FILE_MODE: u32 = 0o700;
/// Permission mode of a permissive token file used by security tests.
pub const PERMISSIVE_FILE_MODE: u32 = 0o644;
/// Whitespace inserted into a token to make it invalid.
pub const TOKEN_FILE_INTERNAL_WHITESPACE: &str = " \t";
/// Permission modes with a group or other bit that private readers reject.
pub const FORBIDDEN_PRIVATE_FILE_MODES: [u32; 2] = [0o640, 0o604];
/// Symlink target name used by symlink tests.
pub const SYMLINK_TARGET_NAME: &str = "symlink-target";
/// State directory name used by tests under a temporary directory.
pub const STATE_DIRECTORY_NAME: &str = "state";
/// Machine ID fixture with a valid value and trailing newline.
pub const MACHINE_ID_VALID_FIXTURE: &str = include_str!("../tests/data/machine_id_valid.txt");
/// Synthetic valid machine ID without the fixture's trailing newline.
pub const TEST_MACHINE_ID: &str = "0123456789abcdef0123456789abcdef";
/// Machine ID fixture with systemd's uninitialized placeholder.
pub const MACHINE_ID_UNINITIALIZED_FIXTURE: &str =
    include_str!("../tests/data/machine_id_uninitialized.txt");
/// Machine ID fixture containing only a newline.
pub const MACHINE_ID_EMPTY_FIXTURE: &str = include_str!("../tests/data/machine_id_empty.txt");
/// Configuration format version rejected by tests.
pub const UNSUPPORTED_CONFIG_FORMAT: u32 = 2;

/// Unauthorized RFC 9457 problem fixture.
pub const PROBLEM_UNAUTHORIZED_JSON: &str = include_str!("../tests/data/problem_unauthorized.json");
/// Internal server error RFC 9457 problem fixture.
pub const PROBLEM_INTERNAL_JSON: &str = include_str!("../tests/data/problem_internal.json");
/// Body text that is not an RFC 9457 problem.
pub const NOT_A_PROBLEM_TEXT: &str = include_str!("../tests/data/not_a_problem.txt");
/// Large body text that is not an RFC 9457 problem.
pub const NOT_A_PROBLEM_LARGE_TEXT: &str = include_str!("../tests/data/not_a_problem_large.txt");
/// Metadata response body fixture.
pub const META_JSON: &str = include_str!("../tests/data/meta.json");
/// Raw HTTP response fixture for a successful metadata reply.
pub const HTTP_META_OK_RESPONSE: &[u8] = include_bytes!("../tests/data/http_meta_ok.txt");
/// Raw HTTP response fixture for an unauthorized problem.
pub const HTTP_UNAUTHORIZED_RESPONSE: &[u8] = include_bytes!("../tests/data/http_unauthorized.txt");
/// Redirect response template carrying the target location placeholder.
pub const HTTP_REDIRECT_RESPONSE_TEMPLATE: &str = include_str!("../tests/data/http_redirect.txt");
/// Placeholder replaced with the redirect target URL in the redirect fixture.
pub const HTTP_REDIRECT_LOCATION_PLACEHOLDER: &str = "{{LOCATION}}";
/// Prefix of a GET request line in the scripted server's raw request log.
pub const HTTP_GET_METHOD_PREFIX: &str = "GET ";
/// Prefix of a POST request line in the scripted server's raw request log.
pub const HTTP_POST_METHOD_PREFIX: &str = "POST ";
/// HTTP status code of a temporary redirect.
pub const HTTP_STATUS_TEMPORARY_REDIRECT: u16 = 307;
/// HTTP status code of an internal server error.
pub const HTTP_STATUS_INTERNAL_SERVER_ERROR: u16 = 500;
/// HTTP status code of a service unavailable error.
pub const HTTP_STATUS_SERVICE_UNAVAILABLE: u16 = 503;
/// Synthetic URL username used for redaction tests.
pub const TEST_URL_USERNAME: &str = "synthetic-user";
/// Synthetic URL password used for redaction tests.
pub const TEST_URL_PASSWORD: &str = "synthetic-password";
/// Separator marking userinfo in a URL.
pub const URL_USERINFO_SEPARATOR: &str = "@";

/// Timeout used by command runner timeout tests, in milliseconds.
pub const COMMAND_TEST_TIMEOUT_MILLISECONDS: u64 = 200;
/// Maximum prompt-return latency expected from a timed-out command test, in
/// milliseconds.
pub const COMMAND_TEST_PROMPT_RETURN_MILLISECONDS: u128 = 1000;
/// Timeout used by successful command runner tests, in milliseconds.
pub const COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS: u64 = 10_000;
/// Shell program used by command runner tests.
pub const COMMAND_TEST_SHELL_PROGRAM: &str = "/bin/sh";
/// Flag that passes a command string to the test shell.
pub const COMMAND_TEST_SHELL_COMMAND_FLAG: &str = "-c";
/// Shell script printing success output in command runner tests.
pub const COMMAND_TEST_SUCCESS_SCRIPT: &str = "printf 'bounded-command-success'";
/// Output expected from the command runner success script.
pub const COMMAND_TEST_SUCCESS_OUTPUT: &str = "bounded-command-success";
/// Shell script printing success output and failure stderr in command runner
/// tests.
pub const COMMAND_TEST_STDOUT_AND_STDERR_SCRIPT: &str =
    "printf 'bounded-command-success'; printf 'bounded-command-failure' >&2";
/// Shell script hanging longer than the command runner timeout.
pub const COMMAND_TEST_HUNG_SCRIPT: &str = "sleep 5";
/// Shell script whose background descendant keeps the output pipe open.
pub const COMMAND_TEST_DESCENDANT_SCRIPT: &str = "sleep 5 &";
/// Shell script writing stderr and exiting unsuccessfully.
pub const COMMAND_TEST_FAILURE_SCRIPT: &str = "printf 'bounded-command-failure' >&2; exit 1";
/// Stderr expected from the command runner failure script.
pub const COMMAND_TEST_FAILURE_STDERR: &str = "bounded-command-failure";
/// Shell script exiting unsuccessfully without stderr.
pub const COMMAND_TEST_EMPTY_FAILURE_SCRIPT: &str = "exit 1";
/// Shell script writing bytes that are not UTF-8.
pub const COMMAND_TEST_INVALID_UTF8_SCRIPT: &str = "printf '\\377'";
/// Byte written by [`COMMAND_TEST_INVALID_UTF8_SCRIPT`].
pub const COMMAND_TEST_INVALID_UTF8_BYTE: u8 = 0xff;
/// Synthetic missing program used to test command spawn failures.
pub const COMMAND_TEST_MISSING_PROGRAM: &str = "otti-synthetic-missing-command";
/// Missing program path used to test command spawn failures.
pub const COMMAND_TEST_MISSING_PROGRAM_PATH: &str = "/nonexistent/otti-test/vmrun";
/// Synthetic I/O error message used to test command error display.
pub const COMMAND_TEST_IO_ERROR_MESSAGE: &str = "synthetic command I/O error";

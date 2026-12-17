//! Constants of the crate.

/// Program name of the CLI binary.
pub const CLI_PROGRAM_NAME: &str = "otti";
/// Environment variable holding the default server URL.
pub const ENV_SERVER_URL: &str = "OTTI_SERVER";
/// Environment variable holding the default token file path.
pub const ENV_TOKEN_FILE: &str = "OTTI_TOKEN_FILE";
/// Default base URL of the Otti server.
pub const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:8787";

/// Scheme of plain HTTP server URLs.
pub const HTTP_SCHEME: &str = "http";
/// Scheme of HTTPS server URLs.
pub const HTTPS_SCHEME: &str = "https";
/// Path segment separator used when joining endpoint paths to a base URL.
pub const URL_PATH_SEPARATOR: char = '/';

/// Header name carrying the bearer token on API requests.
pub const AUTHORIZATION_HEADER_NAME: &str = "Authorization";
/// User agent sent with API requests.
pub const CLI_USER_AGENT: &str = concat!("otti/", env!("CARGO_PKG_VERSION"));
/// Connect timeout of API requests, in seconds.
pub const API_CONNECT_TIMEOUT_SECONDS: u64 = 5;
/// Global timeout of a complete API request, in seconds.
pub const API_GLOBAL_TIMEOUT_SECONDS: u64 = 10;
/// Per-read timeout of API response bodies, in seconds.
pub const API_READ_TIMEOUT_SECONDS: u64 = 8;
/// Maximum redirects a CLI API request follows, so bearer tokens never leave
/// the configured origin.
pub const API_MAX_REDIRECTS: u32 = 0;

/// First HTTP status code treated as success.
pub const HTTP_STATUS_SUCCESS_MIN: u16 = 200;
/// First HTTP status code after the success range.
pub const HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE: u16 = 300;
/// HTTP status code of an unauthorized response.
pub const HTTP_STATUS_UNAUTHORIZED: u16 = 401;
/// HTTP status code of a forbidden response.
pub const HTTP_STATUS_FORBIDDEN: u16 = 403;
/// First HTTP status code in the client error range.
pub const HTTP_STATUS_CLIENT_ERROR_MIN: u16 = 400;
/// First HTTP status code after the client error range.
pub const HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE: u16 = 500;

/// Prefix of an API error message carrying the HTTP status.
pub const HTTP_ERROR_MESSAGE_PREFIX: &str = "HTTP ";
/// Separator between an HTTP status and a problem code in an error message.
pub const HTTP_ERROR_STATUS_SEPARATOR: &str = " ";
/// Separator between a problem code and its detail in an error message.
pub const PROBLEM_CODE_DETAIL_SEPARATOR: &str = ": ";
/// Prefix of the candidate list appended to an ambiguous problem message.
pub const PROBLEM_CANDIDATES_PREFIX: &str = " (candidates: ";
/// Separator between candidates in an error message.
pub const PROBLEM_CANDIDATE_SEPARATOR: &str = ", ";
/// Suffix of the candidate list appended to an ambiguous problem message.
pub const PROBLEM_CANDIDATES_SUFFIX: &str = ")";

/// Fallback problem title when an error body is not a valid RFC 9457 problem.
pub const FALLBACK_PROBLEM_TITLE: &str = "HTTP error";
/// Fallback problem code when an error body is not a valid RFC 9457 problem.
pub const FALLBACK_PROBLEM_CODE: &str = "http_error";

/// Prefix of a message when an API request could not be sent.
pub const API_REQUEST_FAILED_PREFIX: &str = "request to ";
/// Separator between the API request URL and its failure cause.
pub const API_REQUEST_FAILED_SEPARATOR: &str = " failed: ";
/// Prefix of a message when reading an API response body failed.
pub const API_RESPONSE_READ_FAILED_PREFIX: &str = "failed to read response body: ";
/// Prefix of a message when an API response body is not valid JSON.
pub const API_INVALID_RESPONSE_JSON_PREFIX: &str = "invalid JSON response: ";

/// Line terminator of formatted command output.
pub const LINE_TERMINATOR: &str = "\n";
/// Separator between fields on a human-readable output line.
pub const OUTPUT_FIELD_SEPARATOR: &str = " ";
/// Separator before an impact path step.
pub const OUTPUT_PATH_SEPARATOR: &str = " -> ";
/// Separator between an impact step's edge kind and node.
pub const OUTPUT_STEP_SEPARATOR: &str = ":";

/// Human-readable label of a `hosts` edge.
pub const OUTPUT_EDGE_HOSTS: &str = "hosts";
/// Human-readable label of a `depends_on` edge.
pub const OUTPUT_EDGE_DEPENDS_ON: &str = "depends_on";
/// Human-readable label of a `startup` edge.
pub const OUTPUT_EDGE_STARTUP: &str = "startup";
/// Human-readable label of a `route_destination` edge.
pub const OUTPUT_EDGE_ROUTE_DESTINATION: &str = "route_destination";
/// Human-readable label of a `route_via` edge.
pub const OUTPUT_EDGE_ROUTE_VIA: &str = "route_via";

/// Exit code of a successful command.
pub const EXIT_CODE_SUCCESS: u8 = 0;
/// Exit code of a domain outcome that is not a success.
pub const EXIT_CODE_DOMAIN: u8 = 1;
/// Exit code of a usage, configuration, connection, auth or server failure.
pub const EXIT_CODE_FAILURE: u8 = 2;
/// Separator between label key and value in `--label` arguments.
pub const LABEL_ARGUMENT_SEPARATOR: &str = "=";
/// Path value that selects standard input for label files.
pub const STANDARD_INPUT_PATH: &str = "-";
/// Prefix of a usage error for a malformed `--label` argument.
pub const USAGE_INVALID_LABEL_ARGUMENT_PREFIX: &str = "invalid label argument: ";
/// Prefix of a usage error for a malformed labels map file.
pub const USAGE_INVALID_LABELS_MAP_PREFIX: &str = "invalid labels map: ";
/// Usage error for a `check` invocation without labels input.
pub const USAGE_MISSING_LABELS_INPUT: &str = "check requires --labels or at least one --label";
/// Human-readable output label of an error-severity violation.
pub const OUTPUT_SEVERITY_ERROR: &str = "error";
/// Human-readable output label of a warning-severity violation.
pub const OUTPUT_SEVERITY_WARNING: &str = "warning";

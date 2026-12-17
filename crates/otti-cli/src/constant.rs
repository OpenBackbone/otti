//! Constants of the crate.

use time::format_description::well_known::Rfc3339;

/// Program name of the CLI binary.
pub const CLI_PROGRAM_NAME: &str = "otti";
/// Environment variable holding the default server URL.
pub const ENV_SERVER_URL: &str = "OTTI_SERVER";
/// Environment variable holding the default token file path.
pub const ENV_TOKEN_FILE: &str = "OTTI_TOKEN_FILE";
/// Default base URL of the Otti server.
pub const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:8787";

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

/// Fallback problem title when an error body is not a valid RFC 9457 problem.
pub const FALLBACK_PROBLEM_TITLE: &str = "HTTP error";
/// Fallback problem code when an error body is not a valid RFC 9457 problem.
pub const FALLBACK_PROBLEM_CODE: &str = "http_error";

/// Exit code of a successful command.
pub const EXIT_CODE_SUCCESS: u8 = 0;
/// Exit code of a domain outcome that is not a success.
pub const EXIT_CODE_DOMAIN: u8 = 1;
/// Exit code of a usage, configuration, connection, auth or server failure.
pub const EXIT_CODE_FAILURE: u8 = 2;

/// RFC 3339 format of timestamps in human-readable output.
pub const TIMESTAMP_FORMAT: Rfc3339 = Rfc3339;

//! Constants shared by the Otti binaries and clients.

/// Permission mode of a private state file.
pub const PRIVATE_FILE_MODE: u32 = 0o600;
/// Permission mode of a private state directory.
pub const PRIVATE_DIRECTORY_MODE: u32 = 0o700;
/// Mask selecting permission bits from a file mode.
pub const PERMISSION_BITS_MASK: u32 = 0o777;
/// Random bytes appended to an atomic state temporary file name.
pub const STATE_FILE_TEMP_RANDOM_BYTES: usize = 8;
/// Suffix of a temporary file used while atomically replacing a state file.
pub const STATE_FILE_TEMP_SUFFIX: &str = ".tmp";
/// Error message when a state path exists but is not a directory.
pub const STATE_PATH_NOT_DIRECTORY_MESSAGE: &str = "state path is not a directory";
/// Error message when an atomic state file path has no file name.
pub const STATE_FILE_NAME_MISSING_MESSAGE: &str = "state file path has no file name";
/// Message returned when a private directory is a symbolic link.
pub const PRIVATE_DIRECTORY_SYMLINK_MESSAGE: &str = "private directory must not be a symlink";

/// Timeout in seconds for establishing an HTTP connection.
pub const API_CONNECT_TIMEOUT_SECONDS: u64 = 5;
/// Timeout in seconds for one complete HTTP request.
pub const API_GLOBAL_TIMEOUT_SECONDS: u64 = 10;
/// Timeout in seconds for reading one HTTP response chunk.
pub const API_READ_TIMEOUT_SECONDS: u64 = 8;
/// Maximum number of HTTP redirects followed by a client.
pub const API_MAX_REDIRECTS: u32 = 0;
/// Path separator used when joining endpoint paths.
pub const URL_PATH_SEPARATOR: char = '/';
/// Lowest HTTP success status.
pub const HTTP_STATUS_SUCCESS_MIN: u16 = 200;
/// Exclusive upper bound of HTTP success statuses.
pub const HTTP_STATUS_SUCCESS_MAX_EXCLUSIVE: u16 = 300;
/// HTTP unauthorized status.
pub const HTTP_STATUS_UNAUTHORIZED: u16 = 401;
/// HTTP forbidden status.
pub const HTTP_STATUS_FORBIDDEN: u16 = 403;
/// Lowest HTTP client error status.
pub const HTTP_STATUS_CLIENT_ERROR_MIN: u16 = 400;
/// Exclusive upper bound of HTTP client error statuses.
pub const HTTP_STATUS_CLIENT_ERROR_MAX_EXCLUSIVE: u16 = 500;
/// Prefix of an HTTP error message.
pub const HTTP_ERROR_MESSAGE_PREFIX: &str = "HTTP ";
/// Separator after the HTTP error status.
pub const HTTP_ERROR_STATUS_SEPARATOR: &str = " ";
/// Separator between a problem code and its detail.
pub const PROBLEM_CODE_DETAIL_SEPARATOR: &str = ": ";
/// Prefix of a failed HTTP request message.
pub const API_REQUEST_FAILED_PREFIX: &str = "request to ";
/// Separator between the URL and reason of a failed HTTP request.
pub const API_REQUEST_FAILED_SEPARATOR: &str = " failed: ";
/// Prefix of a failed response-body read message.
pub const API_RESPONSE_READ_FAILED_PREFIX: &str = "failed to read response body: ";
/// Prefix of an invalid JSON response message.
pub const API_INVALID_RESPONSE_JSON_PREFIX: &str = "invalid JSON response: ";
/// Title of the fallback problem built for a non-problem error response.
pub const FALLBACK_PROBLEM_TITLE: &str = "HTTP error";
/// Code of the fallback problem built for a non-problem error response.
pub const FALLBACK_PROBLEM_CODE: &str = "http_error";
/// Maximum characters of response text kept in a fallback problem detail.
pub const FALLBACK_PROBLEM_DETAIL_MAX_LENGTH: usize = 200;

/// Mask of group and other permission bits forbidden on private files
/// (`mode & 0o077 != 0`); owner execute is allowed.
pub const PRIVATE_FILE_FORBIDDEN_MODE_MASK: u32 = 0o077;
/// Message returned when a private file is not a private regular file.
pub const PRIVATE_FILE_INVALID_MESSAGE: &str = "state file is not a private regular file";

/// Message returned when an identity path has no parent directory.
pub const IDENTITY_PATH_MISSING_PARENT_MESSAGE: &str = "identity path has no parent directory";

/// Random bytes in a persisted weak identity.
pub const WEAK_IDENTITY_BYTES: usize = otti_api::constant::NODE_IDENTITY_HEX_LENGTH / 2;
/// File name of the agent's persisted weak identity.
pub const IDENTITY_FILE_NAME: &str = "identity";
/// First lowercase hexadecimal letter byte.
pub const LOWERCASE_HEX_FIRST_BYTE: u8 = b'a';
/// Last lowercase hexadecimal letter byte.
pub const LOWERCASE_HEX_LAST_BYTE: u8 = b'f';

/// Timeout in seconds for a bounded command.
pub const COMMAND_TIMEOUT_SECONDS: u64 = 30;
/// Poll interval in milliseconds while waiting for a bounded command.
pub const COMMAND_PROCESS_POLL_INTERVAL_MILLISECONDS: u64 = 10;
/// Message returned when a command exited unsuccessfully without stderr.
pub const COMMAND_FAILED_EMPTY_STDERR_MESSAGE: &str = "command exited unsuccessfully";
/// Prefix of a bounded command timeout message.
pub const COMMAND_TIMEOUT_MESSAGE_PREFIX: &str = "command timed out";
/// Message returned when a captured output pipe is missing.
pub const COMMAND_PIPE_MISSING_MESSAGE: &str = "command output pipe is missing";
/// Message returned when a captured output pipe reader disconnected.
pub const COMMAND_PIPE_READER_DISCONNECTED_MESSAGE: &str =
    "command output pipe reader disconnected";
/// Prefix of a failed bounded command message.
pub const COMMAND_FAILED_MESSAGE_PREFIX: &str = "command ";
/// Separator between the program and reason of a failed bounded command.
pub const COMMAND_FAILED_MESSAGE_SEPARATOR: &str = " failed: ";
/// Prefix of a bounded command I/O error message.
pub const COMMAND_IO_ERROR_PREFIX: &str = "command I/O error: ";

/// Separator between query string parameters.
pub const QUERY_PARAMETER_SEPARATOR: char = '&';
/// Separator between a query parameter key and value.
pub const QUERY_KEY_VALUE_SEPARATOR: char = '=';
/// Encoded query space byte.
pub const QUERY_SPACE_ENCODING: u8 = b'+';
/// Decoded query space byte.
pub const QUERY_SPACE_BYTE: u8 = b' ';
/// Prefix byte of a percent-encoded query byte.
pub const QUERY_PERCENT_ENCODING_PREFIX: u8 = b'%';
/// Length of a percent-encoded query byte sequence.
pub const QUERY_PERCENT_ENCODING_LENGTH: usize = 3;
/// Radix of percent-encoded query hex digits.
pub const QUERY_PERCENT_ENCODING_RADIX: u32 = 16;
/// Value of a query pair without a key-value separator.
pub const EMPTY_QUERY_COMPONENT: &str = "";

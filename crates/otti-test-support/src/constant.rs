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
/// Symlink target name used by symlink tests.
pub const SYMLINK_TARGET_NAME: &str = "symlink-target";
/// State directory name used by tests under a temporary directory.
pub const STATE_DIRECTORY_NAME: &str = "state";
/// Configuration format version rejected by tests.
pub const UNSUPPORTED_CONFIG_FORMAT: u32 = 2;

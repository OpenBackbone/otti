//! Constants of the scripted test HTTP server.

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

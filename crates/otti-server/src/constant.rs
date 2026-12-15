//! Constants of the crate.

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

/// Format version of the server YAML configuration file.
pub const SERVER_CONFIG_FORMAT: u32 = 1;

/// Default port the HTTP server binds to on loopback.
pub const DEFAULT_PORT: u16 = 8787;

/// Default address the HTTP server binds to: loopback only.
pub const DEFAULT_BIND_ADDRESS: SocketAddr =
    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, DEFAULT_PORT));

/// Default largest request body the server accepts, in bytes (1 MiB).
pub const DEFAULT_MAX_REQUEST_BODY_BYTES: usize = 1_048_576;

/// Application name used to derive the default state directory.
pub const APP_NAME: &str = "otti";
/// Top-level domain paired with the application name for the state directory.
pub const APP_TOP_LEVEL_DOMAIN: &str = "io";
/// Author paired with the application name for the state directory.
pub const APP_AUTHOR: &str = "OpenBackbone";

/// File name of the SQLite database inside the state directory.
pub const DATABASE_FILE_NAME: &str = "otti.sqlite";

/// Server package version reported by `GET /v1/meta`.
pub const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Path of the metadata endpoint in the `/v1` API.
pub const META_PATH: &str = "/v1/meta";

/// Title of the generated OpenAPI document.
pub const OPENAPI_TITLE: &str = "Otti API";
/// Description of the generated OpenAPI document.
pub const OPENAPI_DESCRIPTION: &str = "JSON API of the Otti infrastructure map.";

/// Title of the `404 not_found` problem.
pub const PROBLEM_TITLE_NOT_FOUND: &str = "Not found";
/// Detail of the `404 not_found` problem.
pub const PROBLEM_DETAIL_NOT_FOUND: &str = "no route matched the request";
/// Title of the `405 method_not_allowed` problem.
pub const PROBLEM_TITLE_METHOD_NOT_ALLOWED: &str = "Method not allowed";
/// Detail of the `405 method_not_allowed` problem.
pub const PROBLEM_DETAIL_METHOD_NOT_ALLOWED: &str = "the route does not support this HTTP method";
/// Title of the `413 payload_too_large` problem.
pub const PROBLEM_TITLE_PAYLOAD_TOO_LARGE: &str = "Payload too large";
/// Detail of the `413 payload_too_large` problem.
pub const PROBLEM_DETAIL_PAYLOAD_TOO_LARGE: &str = "the request body exceeds the configured limit";
/// Title of the `500 internal_error` problem.
pub const PROBLEM_TITLE_INTERNAL: &str = "Internal server error";
/// Detail of the `500 internal_error` problem.
pub const PROBLEM_DETAIL_INTERNAL: &str = "the server could not complete the request";

/// Prefix of the startup line written to stderr once the server is listening.
pub const SERVER_LISTENING_LOG_PREFIX: &str = "otti-server listening on ";
/// Prefix of an internal server error logged to stderr.
pub const SERVER_ERROR_LOG_PREFIX: &str = "otti-server error: ";
/// Message prefix of [`crate::cli::CommandLineError::DatabaseMissing`].
pub const DATABASE_MISSING_MESSAGE: &str = "database file does not exist";
/// Message passed to `expect` when registering a shutdown signal listener fails.
pub const SHUTDOWN_SIGNAL_ERROR_MESSAGE: &str = "failed to listen for a shutdown signal";

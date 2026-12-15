//! Constants of the crate.

/// Format version of the server YAML configuration file.
pub const SERVER_CONFIG_FORMAT: u32 = 1;

/// Default address the HTTP server binds to: loopback only.
pub const DEFAULT_BIND_ADDRESS: &str = "127.0.0.1:8787";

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

/// Title of the `404 not_found` problem.
pub const PROBLEM_TITLE_NOT_FOUND: &str = "Not found";
/// Detail of the `404 not_found` problem.
pub const PROBLEM_DETAIL_NOT_FOUND: &str = "no route matched the request";
/// Title of the `500 internal_error` problem.
pub const PROBLEM_TITLE_INTERNAL: &str = "Internal server error";
/// Detail of the `500 internal_error` problem.
pub const PROBLEM_DETAIL_INTERNAL: &str = "the server could not complete the request";

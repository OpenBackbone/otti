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
/// Path of the join endpoint in the `/v1` API.
pub const JOIN_PATH: &str = "/v1/join";
/// Path of the join-token creation endpoint in the `/v1` API.
pub const JOIN_TOKENS_PATH: &str = "/v1/join-tokens";
/// Path of the token collection endpoint in the `/v1` API.
pub const TOKENS_PATH: &str = "/v1/tokens";
/// Path template of one token endpoint in the `/v1` API.
pub const TOKEN_DELETE_PATH: &str = "/v1/tokens/{id}";
/// Path of the report ingestion endpoint in the `/v1` API.
pub const REPORTS_PATH: &str = "/v1/reports";
/// Path of the heartbeat endpoint in the `/v1` API.
pub const HEARTBEAT_PATH: &str = "/v1/heartbeat";
/// Path of the leaving endpoint in the `/v1` API.
pub const LEAVING_PATH: &str = "/v1/leaving";
/// Path of the graph endpoint in the `/v1` API.
pub const GRAPH_PATH: &str = "/v1/graph";
/// Path of the node lookup endpoint in the `/v1` API.
pub const NODES_PATH: &str = "/v1/nodes";
/// Path of the impact endpoint in the `/v1` API.
pub const IMPACT_PATH: &str = "/v1/impact";
/// Path of the label check endpoint in the `/v1` API.
pub const CHECK_PATH: &str = "/v1/check";
/// Path of the identity link collection endpoint in the `/v1` API.
pub const IDENTITY_LINKS_PATH: &str = "/v1/identity-links";
/// Path template of one identity link endpoint in the `/v1` API.
pub const IDENTITY_LINK_DELETE_PATH: &str = "/v1/identity-links/{subject_reporter}";
/// Path of the conflict resolution endpoint in the `/v1` API.
pub const CONFLICT_RESOLVE_PATH: &str = "/v1/conflicts/resolve";
/// Query parameter naming the public ID or alias to look up.
pub const NODES_QUERY_PARAMETER: &str = "query";
/// Query parameter naming the impact root public ID or alias.
pub const IMPACT_ROOT_PARAMETER: &str = "root";

/// Quotes around an entity tag's opaque value.
pub const ENTITY_TAG_QUOTE: char = '"';
/// Prefix marking a weak entity tag.
pub const ENTITY_TAG_WEAK_PREFIX: &str = "W/";
/// `If-None-Match` value that matches any current representation.
pub const IF_NONE_MATCH_ANY: &str = "*";
/// Separator between entity tags in an `If-None-Match` list.
pub const IF_NONE_MATCH_LIST_SEPARATOR: char = ',';
/// Value of the `Vary` header on ETag responses: responses depend on the
/// bearer token.
pub const VARY_AUTHORIZATION: &str = "Authorization";

/// Separator between query parameters in a raw query string.
pub const QUERY_PARAMETER_SEPARATOR: char = '&';
/// Separator between a query parameter name and its value.
pub const QUERY_KEY_VALUE_SEPARATOR: char = '=';
/// Byte value of a `+` encoding a space in a query component.
pub const QUERY_SPACE_ENCODING: u8 = b'+';
/// Byte value of a space in a decoded query component.
pub const QUERY_SPACE_BYTE: u8 = b' ';
/// Prefix of a percent-encoded byte in a query component.
pub const QUERY_PERCENT_ENCODING_PREFIX: u8 = b'%';
/// Length of a percent-encoded escape sequence (`%XX`).
pub const QUERY_PERCENT_ENCODING_LENGTH: usize = 3;
/// Radix of percent-encoding hex digits.
pub const QUERY_PERCENT_ENCODING_RADIX: u32 = 16;
/// Empty value used when a query pair has no `=`.
pub const EMPTY_QUERY_COMPONENT: &str = "";

/// Scheme name of an `Authorization` header carrying a bearer token.
pub const AUTHORIZATION_BEARER_SCHEME: &str = "Bearer";
/// Separator between the bearer scheme and its token.
pub const AUTHORIZATION_HEADER_SEPARATOR: &str = " ";
/// `WWW-Authenticate` value sent with `401` responses.
pub const WWW_AUTHENTICATE_BEARER: &str = "Bearer";
/// File name of the bootstrap admin token inside the state directory.
pub const ADMIN_TOKEN_FILE_NAME: &str = "admin.token";
/// Temporary file name used while atomically replacing the admin token file.
pub const ADMIN_TOKEN_TEMP_FILE_NAME: &str = "admin.token.tmp";
/// Permissions required of the bootstrap admin token file.
pub const ADMIN_TOKEN_FILE_MODE: u32 = 0o600;
/// Permission bits reported when checking the bootstrap admin token file.
pub const ADMIN_TOKEN_FILE_PERMISSION_BITS_MASK: u32 = 0o777;
/// Permission bits a private admin token file may not have (group and other).
pub const ADMIN_TOKEN_FILE_FORBIDDEN_MODE_MASK: u32 = 0o077;
/// Line ending written after the bootstrap admin token.
pub const ADMIN_TOKEN_FILE_TRAILING_NEWLINE: &str = "\n";
/// Default lifetime of a single-use join token, in seconds (15 minutes).
pub const DEFAULT_JOIN_TOKEN_TTL_SECONDS: u32 = 900;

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
/// Title of the `400 unsupported_report_format` problem.
pub const PROBLEM_TITLE_UNSUPPORTED_REPORT_FORMAT: &str = "Unsupported report format";
/// Detail of the `400 unsupported_report_format` problem.
pub const PROBLEM_DETAIL_UNSUPPORTED_REPORT_FORMAT: &str =
    "the report format is not supported by this server";
/// Title of the `413 metadata_too_large` problem.
pub const PROBLEM_TITLE_METADATA_TOO_LARGE: &str = "Metadata too large";
/// Prefix of the `413 metadata_too_large` detail before the node key.
pub const PROBLEM_DETAIL_METADATA_TOO_LARGE_PREFIX: &str = "metadata of node ";
/// Separator between the node key and its metadata limit in the
/// `413 metadata_too_large` detail.
pub const PROBLEM_DETAIL_METADATA_TOO_LARGE_SEPARATOR: &str = " exceeds the configured limit of ";
/// Suffix after the metadata limit in the `413 metadata_too_large` detail.
pub const PROBLEM_DETAIL_METADATA_TOO_LARGE_SUFFIX: &str = " bytes";

/// OpenAPI description of the `400` response of `POST /v1/reports`, which can
/// carry the `invalid_request` or `unsupported_report_format` code.
pub const REPORT_BAD_REQUEST_DESCRIPTION: &str =
    "Invalid request (invalid_request) or unsupported report format (unsupported_report_format)";
/// OpenAPI description of the `413` response of `POST /v1/reports`, which can
/// carry the `payload_too_large` or `metadata_too_large` code.
pub const REPORT_PAYLOAD_TOO_LARGE_DESCRIPTION: &str =
    "Payload too large (payload_too_large) or metadata too large (metadata_too_large)";

/// Prefix of the startup line written to stderr once the server is listening.
pub const SERVER_LISTENING_LOG_PREFIX: &str = "otti-server listening on ";
/// Prefix of an internal server error logged to stderr.
pub const SERVER_ERROR_LOG_PREFIX: &str = "otti-server error: ";
/// Message prefix of [`crate::cli::CommandLineError::DatabaseMissing`].
pub const DATABASE_MISSING_MESSAGE: &str = "database file does not exist";
/// Message passed to `expect` when registering a shutdown signal listener fails.
pub const SHUTDOWN_SIGNAL_ERROR_MESSAGE: &str = "failed to listen for a shutdown signal";

/// Title of the `401 unauthorized` problem.
pub const PROBLEM_TITLE_UNAUTHORIZED: &str = "Unauthorized";
/// Detail of the `401 unauthorized` problem.
pub const PROBLEM_DETAIL_UNAUTHORIZED: &str = "missing or invalid bearer token";
/// Title of the `403 forbidden` problem.
pub const PROBLEM_TITLE_FORBIDDEN: &str = "Forbidden";
/// Detail of the `403 forbidden` problem.
pub const PROBLEM_DETAIL_FORBIDDEN: &str = "the token scope does not allow this action";
/// Title of the `400 invalid_request` problem.
pub const PROBLEM_TITLE_INVALID_REQUEST: &str = "Invalid request";
/// Title of the `401 join_token_invalid` problem.
pub const PROBLEM_TITLE_INVALID_JOIN_TOKEN: &str = "Invalid join token";
/// Detail of the `401 join_token_invalid` problem.
pub const PROBLEM_DETAIL_INVALID_JOIN_TOKEN: &str =
    "the join token is invalid, expired, revoked or already used";
/// Detail of `404 not_found` when a token ID matches no token.
pub const PROBLEM_DETAIL_TOKEN_NOT_FOUND: &str = "no token has this ID";
/// Detail of `400 invalid_request` when creating a join-scoped token through
/// `POST /v1/tokens`.
pub const PROBLEM_DETAIL_JOIN_SCOPE_NOT_CREATABLE: &str =
    "scope join is created only by POST /v1/join-tokens";
/// Detail of `400 invalid_request` when a collect token has no reporter.
pub const PROBLEM_DETAIL_COLLECT_REQUIRES_REPORTER: &str = "a collect token requires a reporter_id";
/// Detail of `400 invalid_request` when a non-collect token names a reporter.
pub const PROBLEM_DETAIL_REPORTER_NOT_ALLOWED: &str = "only a collect token may set a reporter_id";
/// Detail of `400 invalid_request` for a non-positive token lifetime.
pub const PROBLEM_DETAIL_TTL_NOT_POSITIVE: &str = "ttl_seconds must be at least 1";
/// Detail of `400 invalid_request` for a malformed node identity hash.
pub const PROBLEM_DETAIL_IDENTITY_HASH_INVALID: &str =
    "identity_hash must be a lowercase hex node identity hash";
/// Detail of `400 invalid_request` when a JSON body cannot be parsed.
pub const PROBLEM_DETAIL_INVALID_BODY: &str = "request body is not valid JSON for this endpoint";
/// Detail of `400 invalid_request` when revoking would leave no admin token.
pub const PROBLEM_DETAIL_LAST_ADMIN_TOKEN: &str = "cannot revoke the last unrevoked admin token";
/// Detail of `400 invalid_request` for a collect token reporter outside the
/// node identity hash format.
pub const PROBLEM_DETAIL_REPORTER_ID_INVALID: &str =
    "reporter_id must be a lowercase hex node identity hash";
/// Title of the `404 impact_root_not_found` problem.
pub const PROBLEM_TITLE_IMPACT_ROOT_NOT_FOUND: &str = "Impact root not found";
/// Detail of the `404 impact_root_not_found` problem.
pub const PROBLEM_DETAIL_IMPACT_ROOT_NOT_FOUND: &str =
    "no node has the query as its public ID or alias";
/// Title of the `409 impact_root_ambiguous` problem.
pub const PROBLEM_TITLE_IMPACT_ROOT_AMBIGUOUS: &str = "Ambiguous impact root";
/// Detail of the `409 impact_root_ambiguous` problem.
pub const PROBLEM_DETAIL_IMPACT_ROOT_AMBIGUOUS: &str =
    "the query matches more than one node; see candidates";
/// Title of the `409 unknown_instance` problem.
pub const PROBLEM_TITLE_UNKNOWN_INSTANCE: &str = "Unknown instance";
/// Detail of the `409 unknown_instance` problem.
pub const PROBLEM_DETAIL_UNKNOWN_INSTANCE: &str =
    "the instance is not the reporter's current or superseded instance";
/// Detail of `400 invalid_request` for a missing or malformed query string.
pub const PROBLEM_DETAIL_INVALID_QUERY: &str =
    "the query string is missing a required parameter or malformed";
/// Detail of `400 invalid_request` for an empty query parameter value.
pub const PROBLEM_DETAIL_QUERY_VALUE_EMPTY: &str = "the query parameter value must not be empty";
/// Detail of `400 invalid_request` for an empty label check host.
pub const PROBLEM_DETAIL_HOST_EMPTY: &str = "host must not be empty";
/// Detail of `400 invalid_request` for a malformed `subject_reporter`.
pub const PROBLEM_DETAIL_SUBJECT_REPORTER_INVALID: &str =
    "subject_reporter must be a lowercase hex node identity hash";
/// Detail of `400 invalid_request` for a malformed `host_reporter`.
pub const PROBLEM_DETAIL_HOST_REPORTER_INVALID: &str =
    "host_reporter must be a lowercase hex node identity hash";
/// Detail of `400 invalid_request` for an empty `child_key`.
pub const PROBLEM_DETAIL_CHILD_KEY_EMPTY: &str = "child_key must not be empty";
/// Detail of `400 invalid_request` for a malformed conflict reporter.
pub const PROBLEM_DETAIL_CONFLICT_REPORTER_INVALID: &str =
    "reporter must be a lowercase hex node identity hash";

//! Constants used only by the integration tests.

/// Valid config fixture overriding every field.
pub const CONFIG_VALID_YAML: &str = include_str!("../data/config_valid.yaml");
/// Config fixture with only the format field, so defaults apply.
pub const CONFIG_MINIMAL_YAML: &str = include_str!("../data/config_minimal.yaml");
/// Config fixture with a format version the server does not accept.
pub const CONFIG_FORMAT_MISMATCH_YAML: &str = include_str!("../data/config_format_mismatch.yaml");
/// Config fixture with a field outside the schema.
pub const CONFIG_UNKNOWN_FIELD_YAML: &str = include_str!("../data/config_unknown_field.yaml");
/// Config fixture whose field has the wrong type.
pub const CONFIG_PARSE_ERROR_YAML: &str = include_str!("../data/config_parse_error.yaml");
/// Config fixture without the required format field.
pub const CONFIG_MISSING_FORMAT_YAML: &str = include_str!("../data/config_missing_format.yaml");

/// Bind address the valid config fixture sets.
pub const TEST_BIND_ADDRESS: &str = "127.0.0.1:9001";
/// State directory the valid config fixture sets.
pub const TEST_STATE_DIRECTORY: &str = "/var/lib/otti-test";
/// Heartbeat TTL the valid config fixture sets, in seconds.
pub const TEST_HEARTBEAT_TTL_SECONDS: u32 = 60;
/// Boot grace period the valid config fixture sets, in seconds.
pub const TEST_BOOT_GRACE_SECONDS: u32 = 120;
/// Clock skew threshold the valid config fixture sets, in seconds.
pub const TEST_CLOCK_SKEW_SECONDS: u32 = 20;
/// Metadata limit the valid config fixture sets, in bytes.
pub const TEST_MAX_METADATA_BYTES: u32 = 4096;
/// Request body limit the valid config fixture sets, in bytes.
pub const TEST_MAX_REQUEST_BODY_BYTES: usize = 2048;

/// Config format value the mismatch fixture uses.
pub const UNSUPPORTED_CONFIG_FORMAT: u32 = 2;
/// Config file name used for a path that does not exist.
pub const MISSING_CONFIG_FILE_NAME: &str = "missing-config.yaml";

/// Directory name created inside each backup test's temporary directory.
pub const TEST_STATE_DIRECTORY_NAME: &str = "state";
/// Destination file name of a backup in the backup test.
pub const BACKUP_FILE_NAME: &str = "otti-backup.sqlite";

/// API path that matches no route, for the problem response test.
pub const UNKNOWN_ROUTE_PATH: &str = "/v1/not-a-route";
/// Media type of JSON responses.
pub const JSON_CONTENT_TYPE: &str = "application/json";
/// Methods allowed on the metadata route, as sent in the `Allow` header.
pub const META_ALLOWED_METHODS: &str = "GET,HEAD";
/// Tiny request body limit for the body-limit test, in bytes.
pub const TINY_MAX_REQUEST_BODY_BYTES: usize = 4;
/// Request body larger than the tiny body limit.
pub const OVERSIZED_REQUEST_BODY: &str = "0123456789";

/// Path of the committed OpenAPI document, relative to the crate root.
pub const OPENAPI_FILE_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/openapi.json");
/// Environment variable that lets the drift test rewrite `openapi.json`.
pub const OPENAPI_UPDATE_ENVIRONMENT_VARIABLE: &str = "OTTI_UPDATE_OPENAPI";

/// Fixed server time in test states, in Unix seconds.
pub const FIXED_NOW_SECONDS: i64 = 1_000;
/// Fixed server boot time in test states, in Unix seconds.
pub const FIXED_SERVER_BOOT_SECONDS: i64 = 900;

/// Program name used in CLI parsing tests.
pub const CLI_BINARY_NAME: &str = "otti-server";
/// Subcommand name used in CLI parsing tests for serving.
pub const CLI_SERVE_COMMAND: &str = "serve";
/// Subcommand name used in CLI parsing tests for backups.
pub const CLI_BACKUP_COMMAND: &str = "backup";
/// Flag name used in CLI parsing tests for the config path.
pub const CLI_CONFIG_FLAG: &str = "--config";
/// Config path passed in CLI parsing tests.
pub const CLI_CONFIG_FILE_NAME: &str = "server-config.yaml";

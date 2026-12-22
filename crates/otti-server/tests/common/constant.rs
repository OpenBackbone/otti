//! Constants used only by the integration tests.

use otti_api::{REPORT_FORMAT, TokenScope};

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
/// Config fixture whose default change lease is zero.
pub const CONFIG_CHANGE_LEASE_ZERO_YAML: &str =
    include_str!("../data/config_change_lease_zero.yaml");
/// Config fixture whose default change lease exceeds its maximum.
pub const CONFIG_CHANGE_LEASE_ABOVE_MAXIMUM_YAML: &str =
    include_str!("../data/config_change_lease_above_max.yaml");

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
/// Content written to synthetic SQLite sidecar files in backup restore tests.
pub const DATABASE_SIDECAR_CONTENT: &str = "stale sidecar";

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

/// Token creation request that omits the optional fields.
pub const TOKEN_CREATE_READ_JSON: &str = include_str!("../data/token_create_read.json");
/// Join-token creation request with no body fields, so the default TTL applies.
pub const JOIN_TOKEN_CREATE_DEFAULT_JSON: &str =
    include_str!("../data/join_token_create_default.json");
/// Token creation request for an admin token.
pub const TOKEN_CREATE_ADMIN_JSON: &str = include_str!("../data/token_create_admin.json");
/// Token creation request with a field outside the wire schema.
pub const TOKEN_CREATE_UNKNOWN_FIELD_JSON: &str =
    include_str!("../data/token_create_unknown_field.json");
/// Token creation request whose JSON is truncated.
pub const TOKEN_CREATE_MALFORMED_JSON: &str = include_str!("../data/token_create_malformed.json");
/// Join-token creation request with a field outside the wire schema.
pub const JOIN_TOKEN_CREATE_UNKNOWN_FIELD_JSON: &str =
    include_str!("../data/join_token_create_unknown_field.json");

/// Machine ID used to derive the synthetic node identity hash in token tests.
pub const TEST_MACHINE_ID: &[u8] = b"host-a";
/// Machine ID of a second synthetic reporter.
pub const TEST_OTHER_MACHINE_ID: &[u8] = b"host-b";
/// Well-formed token whose ID and secret match no stored token.
pub const UNKNOWN_TOKEN: &str = "otti_00000000000000000000000000000000_0000000000000000000000000000000000000000000000000000000000000000";
/// Token ID that matches no stored token.
pub const UNKNOWN_TOKEN_ID: &str = "ffffffffffffffffffffffffffffffff";
/// Node identity hash with the wrong length.
pub const SHORT_IDENTITY_HASH: &str = "abcd";
/// Authorization header without the Bearer scheme.
pub const AUTHORIZATION_WITHOUT_BEARER: &str = "Basic dGVzdA==";
/// Authorization header with the Bearer scheme and an empty token.
pub const AUTHORIZATION_EMPTY_BEARER: &str = "Bearer ";
/// Join token lifetime used in tests, in seconds.
pub const TEST_JOIN_TOKEN_TTL_SECONDS: u32 = 60;
/// Server time after the test join token expiry, in Unix seconds.
pub const AFTER_JOIN_TOKEN_EXPIRY_SECONDS: i64 =
    FIXED_NOW_SECONDS + TEST_JOIN_TOKEN_TTL_SECONDS as i64 + 1;
/// File mode wider than `0600` used to test the bootstrap permission check.
pub const TEST_WIDE_ADMIN_TOKEN_MODE: u32 = 0o644;
/// Owner-only file mode without group or other bits.
pub const TEST_OWNER_ONLY_ADMIN_TOKEN_MODE: u32 = 0o700;
/// Content of a pre-existing file that blocks the admin token temp path.
pub const ADMIN_TOKEN_BLOCKING_TEMP_CONTENT: &str = "existing temp";
/// File name of a symlink target outside the admin token path.
pub const ADMIN_TOKEN_SYMLINK_TARGET_NAME: &str = "symlink-target";
/// Content written to the symlink target file.
pub const ADMIN_TOKEN_SYMLINK_TARGET_CONTENT: &str = "not a token";
/// Mask selecting the permission bits of a file mode.
pub const PERMISSION_BITS_MASK: u32 = 0o777;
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

/// Valid report fixture sent to `POST /v1/reports`.
pub const REPORT_JSON: &str = include_str!("../data/report.json");
/// Report fixture with a field outside the wire schema.
pub const REPORT_UNKNOWN_FIELD_JSON: &str = include_str!("../data/report_unknown_field.json");
/// Heartbeat fixture with a field outside the wire schema.
pub const HEARTBEAT_UNKNOWN_FIELD_JSON: &str = include_str!("../data/heartbeat_unknown_field.json");
/// Leaving fixture with a field outside the wire schema.
pub const LEAVING_UNKNOWN_FIELD_JSON: &str = include_str!("../data/leaving_unknown_field.json");
/// Leaving fixture whose instance is not the report fixture's instance.
pub const LEAVING_OTHER_INSTANCE_JSON: &str = include_str!("../data/leaving_other_instance.json");
/// Token scopes that must be forbidden on collect-only ingestion endpoints.
pub const NON_COLLECT_SCOPES: [TokenScope; 4] = [
    TokenScope::Read,
    TokenScope::Write,
    TokenScope::Admin,
    TokenScope::Join,
];
/// Host name of the report fixture's subject.
pub const TEST_REPORT_HOST_NAME: &str = "host-a";
/// Report format the server must reject.
pub const TEST_UNSUPPORTED_REPORT_FORMAT: u32 = REPORT_FORMAT + 1;
/// Metadata limit for the metadata-too-large test, in bytes; below the size of
/// the report fixture's metadata JSON.
pub const TEST_SMALL_METADATA_LIMIT_BYTES: u32 = 16;
/// Snapshot hash that matches no stored report.
pub const TEST_NO_REPORT_SNAPSHOT_HASH: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";
/// Sequence number of test heartbeats.
pub const TEST_HEARTBEAT_SEQUENCE: u64 = 1;

/// Report fixture of host-a with its containers and VM child.
pub const REPORT_HOST_A_JSON: &str = include_str!("../data/report_host_a.json");
/// Report fixture of the self-reporting subject with a matching MAC address.
pub const REPORT_VM_A1_JSON: &str = include_str!("../data/report_vm_a1.json");
/// Report fixture whose nodes carry metadata for read filter tests.
pub const REPORT_METADATA_JSON: &str = include_str!("../data/report_metadata.json");
/// Report fixture whose subject is named `host-dup`.
pub const REPORT_HOST_DUP_JSON: &str = include_str!("../data/report_host_dup.json");
/// Label check request with a dangling dependency reference.
pub const LABEL_CHECK_DANGLING_JSON: &str = include_str!("../data/label_check_dangling.json");
/// Label check request whose dependency resolves to the stored graph.
pub const LABEL_CHECK_CLEAN_JSON: &str = include_str!("../data/label_check_clean.json");
/// Identity link request with a field outside the wire schema.
pub const IDENTITY_LINK_UNKNOWN_FIELD_JSON: &str =
    include_str!("../data/identity_link_unknown_field.json");
/// Conflict resolution request with a field outside the wire schema.
pub const CONFLICT_RESOLVE_UNKNOWN_FIELD_JSON: &str =
    include_str!("../data/conflict_resolve_unknown_field.json");
/// Label check request with a field outside the wire schema.
pub const LABEL_CHECK_UNKNOWN_FIELD_JSON: &str =
    include_str!("../data/label_check_unknown_field.json");

/// Machine ID of the synthetic self-reporting subject.
pub const TEST_SUBJECT_MACHINE_ID: &[u8] = b"vm-a1";
/// Public ID of the synthetic VM subject.
pub const VM_A1_PUBLIC_ID: &str = "vm-a1";
/// Public ID of the host's VM child before a link merges it.
pub const HOST_A_CHILD_VM_PUBLIC_ID: &str = "host-a/default/vm-a1";
/// Child key of the host's VM child.
pub const HOST_A_CHILD_VM_KEY: &str = "vm:vm-a1";
/// Child key of the database container.
pub const HOST_A_CHILD_DB_KEY: &str = "container:app/db";
/// Public ID of the database container.
pub const HOST_A_CHILD_DB_PUBLIC_ID: &str = "host-a/app/db";
/// Public ID of the web container.
pub const HOST_A_CHILD_WEB_PUBLIC_ID: &str = "host-a/app/web";
/// Child key of the web container.
pub const HOST_A_CHILD_WEB_KEY: &str = "container:app/web";
/// Group of the host's containers.
pub const APP_GROUP: &str = "app";
/// Public ID shared by the duplicate-name reporters.
pub const HOST_DUP_PUBLIC_ID: &str = "host-dup";
/// Lookup query that matches no node.
pub const MISSING_NODE_QUERY: &str = "host-missing";
/// Dependency reference used by the dangling label check fixture.
pub const DANGLING_REFERENCE: &str = "missing";
/// Label key checked in the label check fixtures.
pub const DEPENDS_ON_LABEL_KEY: &str = "io.otti.depends_on";
/// Empty identifier or query parameter value rejected by validation.
pub const EMPTY_VALUE: &str = "";

/// Duplicate `query` query parameters rejected by the lookup endpoint.
pub const QUERY_DUPLICATE_QUERY_RAW: &str = "query=a&query=b";
/// Duplicate `root` query parameters rejected by the impact endpoint.
pub const QUERY_DUPLICATE_ROOT_RAW: &str = "root=a&root=b";
/// Valid raw query strings and their decoded `query` values.
pub const QUERY_DECODING_TABLE: [(&str, &str); 5] = [
    ("query=a%2Fb", "a/b"),
    ("query=a%2fb", "a/b"),
    ("query=a+b", "a b"),
    ("query=%2B", "+"),
    ("query", EMPTY_VALUE),
];
/// Raw query strings rejected by `get_required_query_parameter` for the
/// `query` parameter.
pub const QUERY_INVALID_INPUTS: [&str; 7] = [
    "query=%4",
    "query=%zz",
    "query=%",
    "query=%FF",
    "other=1",
    QUERY_DUPLICATE_QUERY_RAW,
    "other%zz=1&query=ok",
];

/// Read report fixtures: host-a and vm-a1.
pub const READ_REPORT_FIXTURES: [(&[u8], &str); 2] = [
    (TEST_MACHINE_ID, REPORT_HOST_A_JSON),
    (TEST_SUBJECT_MACHINE_ID, REPORT_VM_A1_JSON),
];
/// Duplicate-name report fixtures for the two synthetic reporters.
pub const DUPLICATE_REPORT_FIXTURES: [(&[u8], &str); 2] = [
    (TEST_MACHINE_ID, REPORT_HOST_DUP_JSON),
    (TEST_OTHER_MACHINE_ID, REPORT_HOST_DUP_JSON),
];
/// Metadata read filter fixtures: one host with metadata-bearing children.
pub const METADATA_REPORT_FIXTURES: [(&[u8], &str); 1] = [(TEST_MACHINE_ID, REPORT_METADATA_JSON)];
/// Metadata key used by metadata fixtures.
pub const METADATA_ROLE_KEY: &str = "role";
/// Second metadata key used by metadata fixtures.
pub const METADATA_SITE_KEY: &str = "site";
/// Metadata filter query parameter selecting the `role` key.
pub const METADATA_ROLE_PARAMETER: &str = "metadata.role";
/// Metadata filter query parameter selecting the `site` key.
pub const METADATA_SITE_PARAMETER: &str = "metadata.site";
/// Role metadata value shared by matching metadata fixtures.
pub const METADATA_ROLE_WEB_VALUE: &str = "web";
/// Role metadata value on the database metadata fixture.
pub const METADATA_ROLE_DB_VALUE: &str = "db";
/// Decoded role metadata value used by parsing tests.
pub const METADATA_ROLE_SYNTHETIC_WEB_VALUE: &str = "synthetic web";
/// Encoded role metadata value used by parsing tests.
pub const METADATA_ROLE_SYNTHETIC_WEB_ENCODED_VALUE: &str = "synthetic+web";
/// Role metadata value matching no web role.
pub const METADATA_ROLE_MISSING_VALUE: &str = "absent";
/// Decoded site metadata path value used by parsing tests.
pub const METADATA_SITE_PATH_VALUE: &str = "a/b";
/// Encoded site metadata path value used by parsing tests.
pub const METADATA_SITE_PATH_ENCODED_VALUE: &str = "a%2Fb";
/// Site metadata value shared by matching metadata fixtures.
pub const METADATA_SITE_HQ_VALUE: &str = "hq";
/// Revision of the synthetic metadata graph.
pub const METADATA_GRAPH_REVISION: &str = "synthetic-revision";
/// Rule ID of a violation unreferenced by any node.
pub const METADATA_UNREFERENCED_VIOLATION_RULE: &str = "lease.failed";
/// Label key of a synthetic unknown label violation.
pub const METADATA_UNKNOWN_LABEL_KEY: &str = "io.otti.unknown";
/// Raw metadata filter with a malformed percent-decoded UTF-8 value.
pub const METADATA_MALFORMED_QUERY: &str = "metadata.role=%FF";
/// Raw metadata filter whose percent-encoded `metadata.` prefix is malformed.
pub const METADATA_MALFORMED_ENCODED_KEY_QUERY: &str = "metadata%2E%ZZ=web";
/// Raw metadata filter with an empty key.
pub const METADATA_EMPTY_KEY_QUERY: &str = "metadata.=web";
/// Raw metadata filter with an empty value.
pub const METADATA_EMPTY_VALUE_QUERY: &str = "metadata.role=";
/// Raw metadata filters repeating the same key.
pub const METADATA_DUPLICATE_QUERY: &str = "metadata.role=web&metadata.role=db";
/// Public ID of the metadata host fixture subject.
pub const METADATA_HOST_PUBLIC_ID: &str = "host-meta";
/// Public ID of the metadata fixture's web child.
pub const METADATA_HOST_WEB_PUBLIC_ID: &str = "host-meta/app/web";
/// Public ID of the metadata fixture's database child.
pub const METADATA_HOST_DB_PUBLIC_ID: &str = "host-meta/app/db";

/// Unrelated strong entity tag that matches no graph revision.
pub const UNRELATED_ENTITY_TAG: &str =
    "\"0000000000000000000000000000000000000000000000000000000000000000\"";
/// Non-matching `If-None-Match` list with a strong and a weak tag.
pub const IF_NONE_MATCH_NON_MATCHING_LIST: &str = "\"x\", W/\"y\"";
/// Optional whitespace padded around an `If-None-Match` entity tag.
pub const IF_NONE_MATCH_WHITESPACE: &str = " ";

/// Separator between a URI path and its query string.
pub const QUERY_STRING_SEPARATOR: &str = "?";
/// Separator between URI path segments in test requests.
pub const URI_PATH_SEPARATOR: &str = "/";

/// Snapshot hash stored in synthetic heartbeats.
pub const TEST_SNAPSHOT_HASH: &str =
    "0000000000000000000000000000000000000000000000000000000000000001";
/// Time of the first heartbeating agent instance, in Unix seconds.
pub const CONFLICT_FIRST_HEARTBEAT_SECONDS: i64 = FIXED_NOW_SECONDS - 20;
/// Time of the second heartbeating agent instance, in Unix seconds.
pub const CONFLICT_SECOND_HEARTBEAT_SECONDS: i64 = FIXED_NOW_SECONDS - 10;
/// Time of the superseded instance's heartbeat that raises the conflict.
pub const CONFLICT_SUPERSEDED_HEARTBEAT_SECONDS: i64 = FIXED_NOW_SECONDS;
/// Identifier bits of the first synthetic agent instance.
pub const TEST_FIRST_INSTANCE_BITS: u128 = 1;
/// Identifier bits of the second synthetic agent instance.
pub const TEST_SECOND_INSTANCE_BITS: u128 = 2;
/// Identifier bits of an instance outside the synthetic reporter's lease.
pub const TEST_UNKNOWN_INSTANCE_BITS: u128 = 3;

/// Intent of the coordination change API tests.
pub const CHANGE_INTENT: &str = "upgrade database";
/// Second intent of the coordination change API tests.
pub const CHANGE_INTENT_OTHER: &str = "restart web";
/// Actor of the coordination change API tests.
pub const CHANGE_ACTOR: &str = "test-operator";
/// Whitespace-only text rejected as an empty change intent, actor or override
/// reason.
pub const CHANGE_BLANK_TEXT: &str = "   ";
/// Empty text rejected as an empty change override reason.
pub const CHANGE_EMPTY_TEXT: &str = "";
/// Reason given when overriding an open change.
pub const CHANGE_OVERRIDE_REASON: &str = "planned maintenance";
/// Custom lease length used by change API tests, in seconds.
pub const CHANGE_CUSTOM_LEASE_SECONDS: u32 = 120;
/// Short lease length used by change expiry tests, in seconds.
pub const CHANGE_SHORT_LEASE_SECONDS: u32 = 60;
/// Renewed lease length used by change API tests, in seconds.
pub const CHANGE_RENEWED_LEASE_SECONDS: u32 = 300;
/// Server time when a change with the custom lease is renewed, in Unix
/// seconds.
pub const T_CHANGE_RENEW_SECONDS: i64 = FIXED_NOW_SECONDS + 100;
/// Server time at which the short change lease has expired, in Unix seconds.
pub const T_CHANGE_EXPIRED_SECONDS: i64 = FIXED_NOW_SECONDS + CHANGE_SHORT_LEASE_SECONDS as i64;
/// Number of concurrent overlapping change opens in the concurrency test.
pub const CONCURRENT_CHANGE_OPEN_COUNT: usize = 20;
/// Change ID that matches no stored change.
pub const MISSING_CHANGE_ID: &str = "missing-change";
/// JSON key of a change's ID.
pub const CHANGE_ID_JSON_KEY: &str = "id";
/// JSON key of the nested change object that flattened responses must omit.
pub const CHANGE_NESTED_JSON_KEY: &str = "change";
/// JSON key holding the grouped blast radius.
pub const CHANGE_BLAST_RADIUS_JSON_KEY: &str = "blast_radius";
/// JSON pointer to the `201` response schema of `POST /v1/changes`.
pub const CHANGE_OPEN_RESPONSE_SCHEMA_POINTER: &str =
    "/paths/~1v1~1changes/post/responses/201/content/application~1json/schema/$ref";
/// OpenAPI schema name of the opened change response.
pub const CHANGE_OPEN_RESPONSE_SCHEMA: &str = "ChangeOpenResponse";
/// OpenAPI schema name of a grouped blast radius source.
pub const BLAST_RADIUS_SOURCE_SCHEMA: &str = "BlastRadiusSource";
/// Placeholder of the change ID in path templates.
pub const PATH_ID_PLACEHOLDER: &str = "{id}";

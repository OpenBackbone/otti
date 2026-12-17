#![allow(dead_code)]

//! Constants used only by the integration tests.

/// Node lookup response fixture with one matching node.
pub const NODE_LOOKUP_JSON: &str = include_str!("../data/node_lookup.json");
/// Impact response fixture with one affected node.
pub const IMPACT_JSON: &str = include_str!("../data/impact.json");
/// Graph response fixture with one node.
pub const GRAPH_JSON: &str = include_str!("../data/graph.json");
/// Join-token creation response fixture.
pub const JOIN_TOKEN_RESPONSE_JSON: &str = include_str!("../data/join_token_response.json");
/// Unauthorized RFC 9457 problem fixture.
pub const PROBLEM_UNAUTHORIZED_JSON: &str = include_str!("../data/problem_unauthorized.json");
/// Impact root not found RFC 9457 problem fixture.
pub const PROBLEM_IMPACT_NOT_FOUND_JSON: &str =
    include_str!("../data/problem_impact_not_found.json");
/// Ambiguous impact root RFC 9457 problem fixture.
pub const PROBLEM_IMPACT_AMBIGUOUS_JSON: &str =
    include_str!("../data/problem_impact_ambiguous.json");
/// Internal server error RFC 9457 problem fixture.
pub const PROBLEM_INTERNAL_JSON: &str = include_str!("../data/problem_internal.json");
/// Contents of the synthetic admin token fixture file, including its newline.
pub const ADMIN_TOKEN_FILE_CONTENT: &str = include_str!("../data/admin_token.txt");
/// Contents of a whitespace-only token fixture file.
pub const EMPTY_TOKEN_FILE_CONTENT: &str = include_str!("../data/empty_token.txt");
/// Contents of a token fixture file with an embedded newline.
pub const MULTILINE_TOKEN_FILE_CONTENT: &str = include_str!("../data/multiline_token.txt");
/// Body text that is not an RFC 9457 problem.
pub const NOT_A_PROBLEM_TEXT: &str = include_str!("../data/not_a_problem.txt");

/// Raw HTTP response fixture for a successful node lookup.
pub const HTTP_NODE_LOOKUP_OK_RESPONSE: &[u8] = include_bytes!("../data/http_node_lookup_ok.txt");
/// Raw HTTP response fixture for an empty node lookup.
pub const HTTP_NODE_LOOKUP_EMPTY_RESPONSE: &[u8] =
    include_bytes!("../data/http_node_lookup_empty.txt");
/// Raw HTTP response fixture for a successful impact computation.
pub const HTTP_IMPACT_OK_RESPONSE: &[u8] = include_bytes!("../data/http_impact_ok.txt");
/// Raw HTTP response fixture for a successful graph read.
pub const HTTP_GRAPH_OK_RESPONSE: &[u8] = include_bytes!("../data/http_graph_ok.txt");
/// Raw HTTP response fixture for a successful join-token creation.
pub const HTTP_JOIN_TOKEN_OK_RESPONSE: &[u8] = include_bytes!("../data/http_join_token_ok.txt");
/// Raw HTTP response fixture for an impact root not found problem.
pub const HTTP_IMPACT_NOT_FOUND_RESPONSE: &[u8] =
    include_bytes!("../data/http_impact_not_found.txt");
/// Raw HTTP response fixture for an ambiguous impact root problem.
pub const HTTP_IMPACT_AMBIGUOUS_RESPONSE: &[u8] =
    include_bytes!("../data/http_impact_ambiguous.txt");
/// Raw HTTP response fixture for an unauthorized problem.
pub const HTTP_UNAUTHORIZED_RESPONSE: &[u8] = include_bytes!("../data/http_unauthorized.txt");
/// Raw HTTP response fixture for an internal server error problem.
pub const HTTP_INTERNAL_ERROR_RESPONSE: &[u8] = include_bytes!("../data/http_internal_error.txt");
/// Raw HTTP redirect response fixture with a location placeholder.
pub const HTTP_REDIRECT_RESPONSE_TEMPLATE: &str = include_str!("../data/http_redirect.txt");
/// Placeholder in the redirect response fixture replaced with a target URL.
pub const HTTP_REDIRECT_LOCATION_PLACEHOLDER: &str = "{{LOCATION}}";
/// Label check response fixture with no violations.
pub const CHECK_RESPONSE_CLEAN_JSON: &str = include_str!("../data/check_response_clean.json");
/// Label check response fixture with one warning violation.
pub const CHECK_RESPONSE_WARNINGS_JSON: &str = include_str!("../data/check_response_warnings.json");
/// Label check response fixture with one error violation.
pub const CHECK_RESPONSE_ERRORS_JSON: &str = include_str!("../data/check_response_errors.json");
/// Flat YAML candidate label fixture.
pub const CHECK_LABELS_FLAT_YAML: &str = include_str!("../data/check_labels_flat.yaml");
/// Flat JSON candidate label fixture.
pub const CHECK_LABELS_FLAT_JSON: &str = include_str!("../data/check_labels_flat.json");
/// Candidate label fixture that is a list instead of a map.
pub const CHECK_LABELS_NOT_A_MAP_YAML: &str = include_str!("../data/check_labels_not_a_map.yaml");
/// Malformed YAML candidate label fixture.
pub const CHECK_LABELS_MALFORMED_YAML: &str = include_str!("../data/check_labels_malformed.yaml");
/// Raw HTTP response fixture for a clean label check.
pub const HTTP_CHECK_OK_CLEAN_RESPONSE: &[u8] = include_bytes!("../data/http_check_ok_clean.txt");
/// Raw HTTP response fixture for a label check with a warning.
pub const HTTP_CHECK_OK_WARNINGS_RESPONSE: &[u8] =
    include_bytes!("../data/http_check_ok_warnings.txt");
/// Raw HTTP response fixture for a label check with an error.
pub const HTTP_CHECK_OK_ERRORS_RESPONSE: &[u8] = include_bytes!("../data/http_check_ok_errors.txt");

/// Synthetic admin token stored in the token file fixture.
pub const TEST_ADMIN_TOKEN: &str = "otti_44444444444444444444444444444444_4444444444444444444444444444444444444444444444444444444444444444";
/// Synthetic server URL used by configuration tests.
pub const TEST_SERVER_URL: &str = "https://otti.example.test";
/// Synthetic server URL used by environment resolution tests.
pub const ENVIRONMENT_SERVER_URL: &str = "https://otti-environment.example.test";
/// Synthetic server URL with an unsupported scheme.
pub const UNSUPPORTED_SCHEME_SERVER_URL: &str = "ftp://otti.example.test";
/// Synthetic server base path used by endpoint joining tests.
pub const TEST_SERVER_BASE_PATH: &str = "/otti";
/// Query value requiring percent-encoding in request tests.
pub const ENCODED_QUERY_VALUE: &str = "host a/db";
/// Expected encoded query value in request tests.
pub const ENCODED_QUERY_VALUE_ENCODED: &str = "host+a%2Fdb";
/// Token file name used by flag resolution tests.
pub const ALTERNATE_TOKEN_FILE_NAME: &str = "custom-admin.token";
/// Token file name that does not exist in missing-file tests.
pub const MISSING_TOKEN_FILE_NAME: &str = "missing-admin.token";
/// Join token value in the join-token response fixture.
pub const TEST_JOIN_TOKEN: &str = "otti_55555555555555555555555555555555_5555555555555555555555555555555555555555555555555555555555555555";

/// Public ID of the synthetic node in the node lookup fixture.
pub const TEST_NODE_PUBLIC_ID: &str = "host-a";
/// Query that matches the synthetic node.
pub const TEST_QUERY: &str = "host-a";
/// Root query used by impact tests.
pub const TEST_ROOT: &str = "host-a/app/db";
/// Expected encoded root query in impact request tests.
pub const ENCODED_ROOT_VALUE: &str = "host-a%2Fapp%2Fdb";
/// Node ID of the affected node in the impact fixture.
pub const TEST_IMPACT_NODE_ID: &str = "node-2";
/// Join token lifetime used by join-token tests, in seconds.
pub const TEST_TTL_SECONDS: u32 = 60;
/// First candidate ID in the ambiguous impact problem fixture.
pub const TEST_CANDIDATE_ONE: &str = "candidate-a";
/// Second candidate ID in the ambiguous impact problem fixture.
pub const TEST_CANDIDATE_TWO: &str = "candidate-b";

/// Program flag selecting the server URL.
pub const CLI_SERVER_FLAG: &str = "--server";
/// Program flag selecting the token file path.
pub const CLI_TOKEN_FILE_FLAG: &str = "--token-file";
/// Token argument that the CLI must reject.
pub const CLI_TOKEN_FLAG: &str = "--token";
/// Program flag selecting JSON output.
pub const CLI_JSON_FLAG: &str = "--json";
/// Program flag selecting the join-token lifetime.
pub const CLI_TTL_SECONDS_FLAG: &str = "--ttl-seconds";
/// The `where` subcommand name.
pub const CLI_WHERE_COMMAND: &str = "where";
/// The `impact` subcommand name.
pub const CLI_IMPACT_COMMAND: &str = "impact";
/// The `graph` subcommand name.
pub const CLI_GRAPH_COMMAND: &str = "graph";
/// The `join-token` subcommand name.
pub const CLI_JOIN_TOKEN_COMMAND: &str = "join-token";
/// The `check` subcommand name.
pub const CLI_CHECK_COMMAND: &str = "check";
/// Program flag selecting the check host.
pub const CLI_HOST_FLAG: &str = "--host";
/// Program flag selecting the check group.
pub const CLI_GROUP_FLAG: &str = "--group";
/// Program flag selecting the candidate labels file.
pub const CLI_LABELS_FLAG: &str = "--labels";
/// Program flag supplying one candidate label.
pub const CLI_LABEL_FLAG: &str = "--label";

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
/// Prefix of an HTTP GET request line.
pub const HTTP_GET_METHOD_PREFIX: &str = "GET ";
/// Prefix of an HTTP POST request line.
pub const HTTP_POST_METHOD_PREFIX: &str = "POST ";
/// Read timeout of the scripted test HTTP server, in milliseconds.
pub const HTTP_READ_TIMEOUT_MILLISECONDS: u64 = 500;
/// Poll interval of the scripted test HTTP server's nonblocking accept loop.
pub const SERVER_POLL_INTERVAL_MILLISECONDS: u64 = 2;
/// Buffer size for reading test HTTP requests, in bytes.
pub const HTTP_READ_BUFFER_BYTES: usize = 4096;

/// HTTP status code of a temporary redirect response.
pub const HTTP_STATUS_TEMPORARY_REDIRECT: u16 = 307;
/// HTTP status code of an internal server error response.
pub const HTTP_STATUS_INTERNAL_SERVER_ERROR: u16 = 500;
/// HTTP status code of a service unavailable response.
pub const HTTP_STATUS_SERVICE_UNAVAILABLE: u16 = 503;
/// HTTP status code of the ambiguous impact fixture.
pub const HTTP_STATUS_CONFLICT: u16 = 409;

/// Synthetic username placed in connection error redaction tests.
pub const TEST_URL_USERNAME: &str = "synthetic-user";
/// Synthetic password placed in connection error redaction tests.
pub const TEST_URL_PASSWORD: &str = "synthetic-password";
/// Separator marking userinfo in a URL.
pub const URL_USERINFO_SEPARATOR: &str = "@";
/// Group of the synthetic candidate node.
pub const TEST_CHECK_GROUP: &str = "app";
/// Candidate dependency label key.
pub const TEST_LABEL_DEPENDS_ON_KEY: &str = "io.otti.depends_on";
/// Candidate dependency label value in the flat label fixtures.
pub const TEST_LABEL_DEPENDS_ON_VALUE: &str = "db";
/// Candidate route host label key.
pub const TEST_LABEL_ROUTE_HOST_KEY: &str = "io.otti.route.web.host";
/// Candidate route host label value in the flat label fixtures.
pub const TEST_LABEL_ROUTE_HOST_VALUE: &str = "web.example.test";
/// Candidate route host label key added by a `--label` argument.
pub const TEST_LABEL_ROUTE_API_HOST_KEY: &str = "io.otti.route.api.host";
/// Candidate route host label value added by a `--label` argument.
pub const TEST_LABEL_ROUTE_API_HOST_VALUE: &str = "api.example.test";
/// Dependency label value that overrides the flat label fixture.
pub const TEST_LABEL_OVERRIDE_VALUE: &str = "cache";
/// Label file name used by candidate label loading tests.
pub const CHECK_LABELS_FILE_NAME: &str = "labels.yaml";
/// Label file name used by non-map candidate label loading tests.
pub const CHECK_LABELS_NOT_A_MAP_FILE_NAME: &str = "not-a-map.yaml";
/// Label file name used by malformed candidate label loading tests.
pub const CHECK_LABELS_MALFORMED_FILE_NAME: &str = "malformed-labels.yaml";
/// Label file name used by missing candidate label loading tests.
pub const CHECK_LABELS_MISSING_FILE_NAME: &str = "missing-labels.yaml";
/// Rule ID of the error violation fixture.
pub const TEST_RULE_REF_DANGLING: &str = "ref.dangling";
/// Label value of the error violation fixture.
pub const TEST_LABEL_DANGLING_VALUE: &str = "missing";
/// Rule ID of the warning violation fixture.
pub const TEST_RULE_LABEL_UNKNOWN_KEY: &str = "label.unknown_key";
/// Label key of the warning violation fixture.
pub const TEST_LABEL_UNKNOWN_KEY: &str = "io.otti.mystery";
/// Label value of the warning violation fixture.
pub const TEST_LABEL_UNKNOWN_VALUE: &str = "unknown";

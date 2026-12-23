//! Constants of the crate.

use uuid::Uuid;

/// The only report format this version accepts.
pub const REPORT_FORMAT: u32 = 1;

/// Scheme of plain HTTP server URLs.
pub const HTTP_SCHEME: &str = "http";
/// Scheme of HTTPS server URLs.
pub const HTTPS_SCHEME: &str = "https";

/// Key of the node identity HMAC. Fixed and public so the hash is specific to Otti.
pub const NODE_IDENTITY_KEY: &[u8] = b"otti-node-identity-v1";

/// systemd's placeholder in `/etc/machine-id` before the first boot.
pub const UNINITIALIZED_MACHINE_ID: &[u8] = b"uninitialized";

/// Hex characters kept from the HMAC in the node identity.
pub const NODE_IDENTITY_HEX_LENGTH: usize = 32;

/// Lowercase hex characters in a SHA-256 hash.
pub const SHA256_HEX_LENGTH: usize = 64;

/// Kind of a physical machine.
pub const NODE_KIND_MACHINE: &str = "machine";
/// Kind of a virtual machine.
pub const NODE_KIND_VM: &str = "vm";
/// Kind of one Compose service, however many replicas it has.
pub const NODE_KIND_CONTAINER: &str = "container";
/// Kind of a service that runs outside containers.
pub const NODE_KIND_SERVICE: &str = "service";
/// Kind of an agentless device reported by a proxy.
pub const NODE_KIND_DEVICE: &str = "device";
/// Kind of a public hostname.
pub const NODE_KIND_ROUTE: &str = "route";

/// Group of a hosted node that has no group of its own.
pub const DEFAULT_GROUP: &str = "default";

/// Prefix some hypervisors prepend to a VM's SMBIOS system UUID.
pub const SMBIOS_UUID_VMWARE_PREFIX: &str = "VMware-";
/// Prefix some hypervisors prepend to a VM's SMBIOS system UUID.
pub const SMBIOS_UUID_VIRTUALIZATION_PREFIX: &str = "Virtualization-";
/// Prefixes stripped before parsing a raw SMBIOS system UUID.
pub const SMBIOS_UUID_PREFIXES: [&str; 2] =
    [SMBIOS_UUID_VMWARE_PREFIX, SMBIOS_UUID_VIRTUALIZATION_PREFIX];
/// Placeholder string some hypervisors report for an unset system UUID.
pub const SMBIOS_UUID_NOT_SETTABLE: &str = "Not Settable";
/// Placeholder string some hypervisors report for an absent system UUID.
pub const SMBIOS_UUID_NOT_PRESENT: &str = "Not Present";
/// Placeholder strings rejected as an unusable system UUID.
pub const SMBIOS_UUID_PLACEHOLDERS: [&str; 2] = [SMBIOS_UUID_NOT_SETTABLE, SMBIOS_UUID_NOT_PRESENT];
/// All-zero UUID, which cannot identify a node.
pub const NIL_UUID: Uuid = Uuid::nil();
/// All-ones UUID some firmware reports when the system UUID is unset.
pub const ALL_F_UUID: Uuid = Uuid::from_u128(u128::MAX);

/// Canonical lowercase text of the SMBIOS UUID used by unit tests.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_CANONICAL: &str = "6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// The test SMBIOS UUID with its first three fields byte-swapped.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_SWAPPED: &str = "2a7c1f6b-4e3d-605f-8a9b-0c1d2e3f4a5b";
/// The test SMBIOS UUID in uppercase.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_UPPER: &str = "6B1F7C2A-3D4E-5F60-8A9B-0C1D2E3F4A5B";
/// The test SMBIOS UUID with the VMware prefix.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_VMWARE_RAW: &str = "VMware-6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// The test SMBIOS UUID with the Virtualization prefix.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_VIRTUALIZATION_RAW: &str =
    "Virtualization-6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// The test SMBIOS UUID in braces.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_BRACED: &str = "{6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b}";
/// The test SMBIOS UUID with no hyphens.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_SIMPLE: &str = "6b1f7c2a3d4e5f608a9b0c1d2e3f4a5b";
/// The test SMBIOS UUID in URN form.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_URN: &str = "urn:uuid:6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// The test SMBIOS UUID with spaces around a field separator and outer
/// whitespace.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_SPACED: &str = " 6b1f7c2a - 3d4e-5f60-8a9b-0c1d2e3f4a5b ";
/// All-zero UUID text, rejected as an identity.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_NIL: &str = "00000000-0000-0000-0000-000000000000";
/// All-ones UUID text, rejected as an identity.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_ALL_F: &str = "ffffffff-ffff-ffff-ffff-ffffffffffff";
/// A UUID text with one hex digit missing.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_SHORT: &str = "6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5";
/// A UUID text with a non-hex character.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_NON_HEX: &str = "zz1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// Empty text, rejected as an identity.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_EMPTY: &str = "";
/// Lowercase spelling of the `Not Settable` placeholder.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_NOT_SETTABLE_LOWER: &str = "not settable";
/// Lowercase spelling of the `Not Present` placeholder.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_NOT_PRESENT_LOWER: &str = "not present";
/// Inputs `normalize_smbios_uuid` must accept, all yielding
/// [`TEST_SMBIOS_UUID_CANONICAL`].
#[cfg(test)]
pub const TEST_SMBIOS_UUID_ACCEPTED_INPUTS: [&str; 8] = [
    TEST_SMBIOS_UUID_CANONICAL,
    TEST_SMBIOS_UUID_UPPER,
    TEST_SMBIOS_UUID_VMWARE_RAW,
    TEST_SMBIOS_UUID_VIRTUALIZATION_RAW,
    TEST_SMBIOS_UUID_BRACED,
    TEST_SMBIOS_UUID_SIMPLE,
    TEST_SMBIOS_UUID_URN,
    TEST_SMBIOS_UUID_SPACED,
];
/// Inputs `normalize_smbios_uuid` must reject.
#[cfg(test)]
pub const TEST_SMBIOS_UUID_REJECTED_INPUTS: [&str; 9] = [
    SMBIOS_UUID_NOT_SETTABLE,
    SMBIOS_UUID_NOT_PRESENT,
    TEST_SMBIOS_UUID_NOT_SETTABLE_LOWER,
    TEST_SMBIOS_UUID_NOT_PRESENT_LOWER,
    TEST_SMBIOS_UUID_NIL,
    TEST_SMBIOS_UUID_ALL_F,
    TEST_SMBIOS_UUID_SHORT,
    TEST_SMBIOS_UUID_NON_HEX,
    TEST_SMBIOS_UUID_EMPTY,
];
/// The two variants `build_smbios_uuid_variants` returns for
/// [`TEST_SMBIOS_UUID_CANONICAL`].
#[cfg(test)]
pub const TEST_SMBIOS_UUID_VARIANTS: [&str; 2] =
    [TEST_SMBIOS_UUID_CANONICAL, TEST_SMBIOS_UUID_SWAPPED];

/// Version of the /v1 API reported by `GET /v1/meta`.
pub const API_VERSION: &str = "v1";

/// Application name used to derive the default state directory.
pub const APP_NAME: &str = "otti";
/// Top-level domain paired with the application name for the state directory.
pub const APP_TOP_LEVEL_DOMAIN: &str = "io";
/// Author paired with the application name for the state directory.
pub const APP_AUTHOR: &str = "OpenBackbone";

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

/// File name of the bootstrap admin token inside the state directory.
pub const ADMIN_TOKEN_FILE_NAME: &str = "admin.token";

/// Prefix of every Otti label key.
pub const LABEL_PREFIX: &str = "io.otti.";

/// Prefix of an Otti label that declares one node metadata key.
pub const METADATA_LABEL_PREFIX: &str = "io.otti.metadata.";

/// Prefix of a producer metadata key owned by the agent runtime.
pub const METADATA_PRODUCER_PREFIX_AGENT: &str = "agent.";
/// Prefix of a producer metadata key owned by the Docker collector.
pub const METADATA_PRODUCER_PREFIX_DOCKER: &str = "docker.";
/// Prefix of a producer metadata key owned by the agentless proxy.
pub const METADATA_PRODUCER_PREFIX_PROXY: &str = "proxy.";
/// Producer metadata prefixes whose keys always win over declared metadata.
pub const METADATA_RESERVED_PREFIXES: [&str; 3] = [
    METADATA_PRODUCER_PREFIX_AGENT,
    METADATA_PRODUCER_PREFIX_DOCKER,
    METADATA_PRODUCER_PREFIX_PROXY,
];
/// Prefix of a read endpoint query parameter that filters on node metadata.
pub const METADATA_FILTER_PARAMETER_PREFIX: &str = "metadata.";
/// Metadata key carrying the agent platform on the self subject node.
pub const AGENT_PLATFORM_METADATA_KEY: &str = "agent.platform";
/// Metadata key holding the image of a Compose service's deterministic replica.
pub const DOCKER_IMAGE_METADATA_KEY: &str = "docker.image";
/// Metadata key carrying the proxy transport of a device node.
pub const PROXY_TRANSPORT_METADATA_KEY: &str = "proxy.transport";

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
/// Path of the coordination change collection endpoint in the `/v1` API.
pub const CHANGES_PATH: &str = "/v1/changes";
/// Path template of one coordination change endpoint in the `/v1` API.
pub const CHANGE_PATH: &str = "/v1/changes/{id}";
/// Path template of the change lease renewal endpoint in the `/v1` API.
pub const CHANGE_RENEW_PATH: &str = "/v1/changes/{id}/renew";
/// Path template of the change close endpoint in the `/v1` API.
pub const CHANGE_CLOSE_PATH: &str = "/v1/changes/{id}/close";
/// Path template of the change abandon endpoint in the `/v1` API.
pub const CHANGE_ABANDON_PATH: &str = "/v1/changes/{id}/abandon";
/// Query parameter naming the public ID or alias to look up.
pub const NODES_QUERY_PARAMETER: &str = "query";
/// Query parameter naming the impact root public ID or alias.
pub const IMPACT_ROOT_PARAMETER: &str = "root";
/// Header name carrying the bearer token on API requests.
pub const AUTHORIZATION_HEADER_NAME: &str = "Authorization";
/// Scheme name of an `Authorization` header carrying a bearer token.
pub const AUTHORIZATION_BEARER_SCHEME: &str = "Bearer";
/// Separator between the bearer scheme and its token.
pub const AUTHORIZATION_HEADER_SEPARATOR: &str = " ";

/// Prefix of every presented token, including the separator after `otti`.
pub const TOKEN_PREFIX: &str = "otti_";
/// Separator between the token ID and its secret.
pub const TOKEN_FIELD_SEPARATOR: &str = "_";
/// Random bytes in a token ID.
pub const TOKEN_ID_BYTES: usize = 16;
/// Random bytes in a token secret.
pub const TOKEN_SECRET_BYTES: usize = 32;
/// Lowercase hex characters in a token ID.
pub const TOKEN_ID_HEX_LENGTH: usize = TOKEN_ID_BYTES * 2;
/// Lowercase hex characters in a token secret.
pub const TOKEN_SECRET_HEX_LENGTH: usize = TOKEN_SECRET_BYTES * 2;

/// Media type of RFC 9457 problem responses.
pub const PROBLEM_CONTENT_TYPE: &str = "application/problem+json";
/// Default `type` URI of an RFC 9457 problem.
pub const PROBLEM_TYPE_DEFAULT: &str = "about:blank";
/// Stable `code` of the `404 not_found` problem.
pub const PROBLEM_CODE_NOT_FOUND: &str = "not_found";
/// Stable `code` of the `405 method_not_allowed` problem.
pub const PROBLEM_CODE_METHOD_NOT_ALLOWED: &str = "method_not_allowed";
/// Stable `code` of the `413 payload_too_large` problem.
pub const PROBLEM_CODE_PAYLOAD_TOO_LARGE: &str = "payload_too_large";
/// Stable `code` of the `401 unauthorized` problem.
pub const PROBLEM_CODE_UNAUTHORIZED: &str = "unauthorized";
/// Stable `code` of the `403 forbidden` problem.
pub const PROBLEM_CODE_FORBIDDEN: &str = "forbidden";
/// Stable `code` of the `400 invalid_request` problem.
pub const PROBLEM_CODE_INVALID_REQUEST: &str = "invalid_request";
/// Stable `code` of the `400 unsupported_report_format` problem.
pub const PROBLEM_CODE_UNSUPPORTED_REPORT_FORMAT: &str = "unsupported_report_format";
/// Stable `code` of the `413 metadata_too_large` problem.
pub const PROBLEM_CODE_METADATA_TOO_LARGE: &str = "metadata_too_large";
/// Stable `code` of the `401 join_token_invalid` problem.
pub const PROBLEM_CODE_JOIN_TOKEN_INVALID: &str = "join_token_invalid";
/// Stable `code` of the `404 impact_root_not_found` problem.
pub const PROBLEM_CODE_IMPACT_ROOT_NOT_FOUND: &str = "impact_root_not_found";
/// Stable `code` of the `409 impact_root_ambiguous` problem.
pub const PROBLEM_CODE_IMPACT_ROOT_AMBIGUOUS: &str = "impact_root_ambiguous";
/// Stable `code` of the `409 unknown_instance` problem.
pub const PROBLEM_CODE_UNKNOWN_INSTANCE: &str = "unknown_instance";
/// Stable `code` of the `404 change_not_found` problem.
pub const PROBLEM_CODE_CHANGE_NOT_FOUND: &str = "change_not_found";
/// Stable `code` of the `404 change_touch_not_found` problem.
pub const PROBLEM_CODE_CHANGE_TOUCH_NOT_FOUND: &str = "change_touch_not_found";
/// Stable `code` of the `409 change_touch_ambiguous` problem.
pub const PROBLEM_CODE_CHANGE_TOUCH_AMBIGUOUS: &str = "change_touch_ambiguous";
/// Stable `code` of the `409 change_conflict` problem.
pub const PROBLEM_CODE_CHANGE_CONFLICT: &str = "change_conflict";
/// Stable `code` of the `409 change_not_open` problem.
pub const PROBLEM_CODE_CHANGE_NOT_OPEN: &str = "change_not_open";
/// Stable `code` of the `400 change_invalid_lease` problem.
pub const PROBLEM_CODE_CHANGE_INVALID_LEASE: &str = "change_invalid_lease";
/// Stable `code` of the `500 internal_error` problem.
pub const PROBLEM_CODE_INTERNAL: &str = "internal_error";

//! Files and values the integration tests share.

use otti_api::constant::{SMBIOS_UUID_NOT_PRESENT, SMBIOS_UUID_NOT_SETTABLE};

/// `report.json`: a machine reporting one VM and one Compose service.
pub const REPORT_JSON: &str = include_str!("../data/report.json");
/// `report_restarted.json`: the same snapshot from a restarted agent.
pub const REPORT_RESTARTED_JSON: &str = include_str!("../data/report_restarted.json");
/// `report_grandchild.json`: a child that carries children of its own.
pub const REPORT_GRANDCHILD_JSON: &str = include_str!("../data/report_grandchild.json");
/// `report_unknown_field.json`: a report with a field the wire does not have.
pub const REPORT_UNKNOWN_FIELD_JSON: &str = include_str!("../data/report_unknown_field.json");
/// `node_router.json`: a node whose kind is not one of the well-known ones.
pub const NODE_ROUTER_JSON: &str = include_str!("../data/node_router.json");
/// `change_open.json`: a change open request with every field set.
pub const CHANGE_OPEN_JSON: &str = include_str!("../data/change_open.json");
/// `change_open_unknown_field.json`: a change open request with an unknown field.
pub const CHANGE_OPEN_UNKNOWN_FIELD_JSON: &str =
    include_str!("../data/change_open_unknown_field.json");
/// `change_open_response.json`: an opened change with grouped blast radius.
pub const CHANGE_OPEN_RESPONSE_JSON: &str = include_str!("../data/change_open_response.json");
/// `change_renew.json`: a change renewal request with an explicit lease.
pub const CHANGE_RENEW_JSON: &str = include_str!("../data/change_renew.json");
/// `change_renew_unknown_field.json`: a renewal request with an unknown field.
pub const CHANGE_RENEW_UNKNOWN_FIELD_JSON: &str =
    include_str!("../data/change_renew_unknown_field.json");
/// `problem_legacy.json`: a problem body written before `conflicts` existed.
pub const PROBLEM_LEGACY_JSON: &str = include_str!("../data/problem_legacy.json");

/// Intent of the change wire tests.
pub const CHANGE_INTENT: &str = "upgrade database";
/// Actor of the change wire tests.
pub const CHANGE_ACTOR: &str = "test-operator";
/// First touch of the change wire tests.
pub const CHANGE_TOUCH: &str = "host-a/app/db";
/// Second touch of the change wire tests.
pub const CHANGE_SECOND_TOUCH: &str = "host-b/default/vm-a1";
/// Lease length in the change open fixture, in seconds.
pub const CHANGE_LEASE_SECONDS: u32 = 120;
/// Override reason in the change open fixture.
pub const CHANGE_OVERRIDE_REASON: &str = "planned maintenance";
/// Lease length in the change renew fixture, in seconds.
pub const CHANGE_RENEW_LEASE_SECONDS: u32 = 300;
/// Positive whole seconds added to a timestamp in `add_seconds` tests.
pub const TIMESTAMP_ADD_SECONDS: u32 = 3661;
/// Change ID used when constructing a change.
pub const CHANGE_ID: &str = "change-1";
/// Token ID that owns the constructed change.
pub const CHANGE_OWNER_TOKEN_ID: &str = "owner-token";
/// Internal node ID of the constructed change touch.
pub const CHANGE_NODE_ID: &str = "reporter-a#container:app/db";
/// Public ID of the constructed change touch source.
pub const CHANGE_SOURCE_PUBLIC_ID: &str = "host-a/app/db";
/// Internal node ID of the blast radius entry.
pub const CHANGE_ENTRY_NODE_ID: &str = "reporter-a#container:app/web";
/// Public ID of the blast radius entry.
pub const CHANGE_ENTRY_PUBLIC_ID: &str = "host-a/app/web";
/// JSON key holding the grouped blast radius.
pub const BLAST_RADIUS_KEY: &str = "blast_radius";
/// JSON key holding the flattened change fields.
pub const CHANGE_ID_KEY: &str = "id";
/// Kind a collector may send that the API does not name; the wire stays a string.
pub const NODE_KIND_ROUTER: &str = "router";

/// Name of the machine the node tests observe.
pub const HOST_A: &str = "host-a";
/// MAC address of the machine the node tests observe.
pub const HOST_A_MAC_ADDRESS: &str = "02:00:00:00:00:01";
/// Name of the Compose service the node tests observe.
pub const CONTAINER_WEB: &str = "web";
/// Compose project the node tests group their service under.
pub const GROUP_APP: &str = "app";
/// Sibling the Compose service starts after.
pub const SERVICE_REDIS: &str = "redis";
/// Replicas of the Compose service the node tests observe.
pub const CONTAINER_REPLICAS: u32 = 3;
/// Replicas of that service that run.
pub const CONTAINER_RUNNING_REPLICAS: u32 = 2;
/// Container image the node tests report as metadata.
pub const CONTAINER_IMAGE: &str = "app.example.test/web:1";

/// `yaml_versioned_v1.yaml`: a versioned configuration matching the test schema.
pub const YAML_VERSIONED_V1: &str = include_str!("../data/yaml_versioned_v1.yaml");
/// `yaml_versioned_v2.yaml`: a newer format whose fields no longer match the
/// test schema.
pub const YAML_VERSIONED_V2: &str = include_str!("../data/yaml_versioned_v2.yaml");
/// `yaml_versioned_unknown_field.yaml`: a matching format with an extra field.
pub const YAML_VERSIONED_UNKNOWN_FIELD: &str =
    include_str!("../data/yaml_versioned_unknown_field.yaml");
/// `yaml_versioned_invalid.yaml`: a matching format with a wrong field type.
pub const YAML_VERSIONED_INVALID: &str = include_str!("../data/yaml_versioned_invalid.yaml");
/// `yaml_versioned_missing_format.yaml`: a configuration without a format.
pub const YAML_VERSIONED_MISSING_FORMAT: &str =
    include_str!("../data/yaml_versioned_missing_format.yaml");

/// Format accepted by the versioned YAML tests.
pub const YAML_EXPECTED_FORMAT: u32 = 1;
/// Name expected from the versioned YAML fixtures.
pub const YAML_TEST_NAME: &str = "sample";
/// Count expected from the versioned YAML fixtures.
pub const YAML_TEST_COUNT: u32 = 3;

/// App name passed to the app directory lookup test.
pub const APP_DIRECTORY_TEST_NAME: &str = "otti-app-directory-test";

/// HTTP loopback server URL accepted by the URL parser.
pub const LOOPBACK_SERVER_URL: &str = "http://127.0.0.1:8787";
/// Text that is not a valid URL.
pub const INVALID_SERVER_URL: &str = "not a url";

/// Canonical lowercase text of the SMBIOS UUID used by the SMBIOS tests.
pub const TEST_SMBIOS_UUID_CANONICAL: &str = "6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// The test SMBIOS UUID with its first three fields byte-swapped.
pub const TEST_SMBIOS_UUID_SWAPPED: &str = "2a7c1f6b-4e3d-605f-8a9b-0c1d2e3f4a5b";
/// The test SMBIOS UUID in uppercase.
pub const TEST_SMBIOS_UUID_UPPER: &str = "6B1F7C2A-3D4E-5F60-8A9B-0C1D2E3F4A5B";
/// The test SMBIOS UUID with the VMware prefix.
pub const TEST_SMBIOS_UUID_VMWARE_RAW: &str = "VMware-6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// The test SMBIOS UUID with the Virtualization prefix.
pub const TEST_SMBIOS_UUID_VIRTUALIZATION_RAW: &str =
    "Virtualization-6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// The test SMBIOS UUID in braces.
pub const TEST_SMBIOS_UUID_BRACED: &str = "{6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b}";
/// The test SMBIOS UUID with no hyphens.
pub const TEST_SMBIOS_UUID_SIMPLE: &str = "6b1f7c2a3d4e5f608a9b0c1d2e3f4a5b";
/// The test SMBIOS UUID in URN form.
pub const TEST_SMBIOS_UUID_URN: &str = "urn:uuid:6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// The test SMBIOS UUID with spaces around a field separator and outer
/// whitespace.
pub const TEST_SMBIOS_UUID_SPACED: &str = " 6b1f7c2a - 3d4e-5f60-8a9b-0c1d2e3f4a5b ";
/// All-zero UUID text, rejected as an identity.
pub const TEST_SMBIOS_UUID_NIL: &str = "00000000-0000-0000-0000-000000000000";
/// All-ones UUID text, rejected as an identity.
pub const TEST_SMBIOS_UUID_ALL_F: &str = "ffffffff-ffff-ffff-ffff-ffffffffffff";
/// A UUID text with one hex digit missing.
pub const TEST_SMBIOS_UUID_SHORT: &str = "6b1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5";
/// A UUID text with a non-hex character.
pub const TEST_SMBIOS_UUID_NON_HEX: &str = "zz1f7c2a-3d4e-5f60-8a9b-0c1d2e3f4a5b";
/// Empty text, rejected as an identity.
pub const TEST_SMBIOS_UUID_EMPTY: &str = "";
/// Lowercase spelling of the `Not Settable` placeholder.
pub const TEST_SMBIOS_UUID_NOT_SETTABLE_LOWER: &str = "not settable";
/// Lowercase spelling of the `Not Present` placeholder.
pub const TEST_SMBIOS_UUID_NOT_PRESENT_LOWER: &str = "not present";
/// Inputs [`normalize_smbios_uuid`](otti_api::normalize_smbios_uuid) must accept, all yielding
/// [`TEST_SMBIOS_UUID_CANONICAL`].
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
/// Inputs [`normalize_smbios_uuid`](otti_api::normalize_smbios_uuid) must reject.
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
/// The two variants [`build_smbios_uuid_variants`](otti_api::build_smbios_uuid_variants) returns for
/// [`TEST_SMBIOS_UUID_CANONICAL`].
pub const TEST_SMBIOS_UUID_VARIANTS: [&str; 2] =
    [TEST_SMBIOS_UUID_CANONICAL, TEST_SMBIOS_UUID_SWAPPED];

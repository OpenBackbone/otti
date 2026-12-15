//! Files and values the integration tests share.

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
/// Metadata key a Docker collector namespaces its facts under.
pub const DOCKER_IMAGE_METADATA_KEY: &str = "docker.image";
/// Container image the node tests report as metadata.
pub const CONTAINER_IMAGE: &str = "app.example.test/web:1";

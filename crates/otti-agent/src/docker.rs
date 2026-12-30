//! Docker container collection over the local Unix socket and Compose grouping.
//!
//! Container aggregation, the Bollard worker source and event watching live in
//! submodules; the public API stays re-exported here.

mod containers;
mod events;
mod source;

pub use containers::{
    DockerCollector, DockerContainer, DockerContainerSource, DockerServiceNode,
    aggregate_docker_containers, parse_compose_depends_on,
};
pub use events::{
    DockerEventFailureKind, DockerEventWatcher, FailureLogThrottle, ReconnectBackoff,
    should_rescan_for_docker_event, try_send_rescan_trigger,
};
pub use source::{
    BollardDockerSource, DockerListRequest, DockerWorkerConnection, DockerWorkerSpawner,
};

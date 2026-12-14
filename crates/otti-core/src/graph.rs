//! Graph computation: a pure function of reports, leases, identity decisions,
//! `now` and config.

use otti_api::{Graph, Timestamp};
use petgraph::stable_graph::StableDiGraph;

use crate::config::Config;
use crate::model::{EdgeWeight, Model};
use crate::store::Inputs;

/// Builds the graph from stored `inputs` at server time `now`.
///
/// Pure: no clock reads, no I/O, no global state. `server_boot` is the server
/// start time used for the boot grace period. Thin wrapper over
/// [`build_model`] followed by [`Model::to_wire`].
pub fn build_graph(
    inputs: &Inputs,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> Graph {
    build_model(inputs, now, server_boot, config).to_wire()
}

/// Builds the in-memory [`Model`] from stored `inputs` at server time `now`.
///
/// Order of work:
///
/// 1. Index reports by reporter and derive each reporter's state:
///    [`crate::state::reporter_state`] for agents (with `leases: None`
///    producing `unknown`) and [`crate::state::proxy_state`] for proxy
///    reports. Emit `clock.skew` and `identity.weak` for the reporter node.
/// 2. `merge_identities` (PR4): match VM reporters to host `Child::Vm` entries
///    by UUID forms or stored `IdentityLink`s; merged nodes keep the agent's
///    name as public ID, add the host-side VM name as alias, and drop the
///    separate host-side VM node. Emit `identity.conflict` and
///    `identity.proposed`. Not implemented in this PR.
/// 3. Create nodes in the `StableDiGraph` and record each new node's
///    `NodeIndex` in `Model::by_id`: subjects, unmerged host VMs, Compose
///    containers ([`crate::compose::ComposeInfo::from_labels`], ignoring
///    one-off and config-hash-less containers), native services. Public IDs
///    and internal IDs come from [`crate::ids`]. Add `Hosts` edges from the
///    host node to each child; propagate child state along those edges with
///    petgraph (`neighbors_directed(host, Outgoing)` or `visit::Bfs`), a
///    merged VM's own lease winning over inheritance. Emit
///    `node.duplicate_name` for repeated public IDs.
/// 4. `add_label_edges` (PR5): parse `io.otti.*` labels into `DependsOn`,
///    `RouteDestination` and `RouteVia` edges and route nodes, and Compose
///    `depends_on` into `Startup` edges within a project (a declared edge to
///    the same target replaces the Startup edge). Emit all `label.*`, `ref.*`
///    and `route.duplicate_host` violations. Not implemented in this PR.
/// 5. Record violations deterministically, compute `revision` via
///    [`crate::revision::revision`] over the inputs and every
///    `(NodeId, NodeState)` pair, and return the `Model`. Sorting into wire
///    order happens in [`Model::to_wire`], not here.
///
/// PR6 queries (`lookup`, `impact`, `blast_radius`) are not part of this
/// function: they read the returned [`Model`] through its
/// [`Model::graph`] accessor and petgraph traversals in a separate query
/// module.
pub fn build_model(
    inputs: &Inputs,
    now: Timestamp,
    server_boot: Timestamp,
    config: &Config,
) -> Model {
    let _ = (inputs, now, server_boot, config);
    // Stub: names the petgraph type the implementation will build.
    let _: StableDiGraph<otti_api::Node, EdgeWeight> = StableDiGraph::new();
    todo!()
}

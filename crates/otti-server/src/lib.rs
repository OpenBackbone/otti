//! HTTP server of Otti: the JSON API under `/v1`, backed by `otti-core`.
//!
//! This is the only crate that depends on `otti-core`. It serves JSON only and
//! has no HTML, WebSocket or TLS.

pub mod auth;
pub mod blocking;
pub mod bootstrap;
pub mod change_routes;
pub mod cli;
pub mod config;
pub mod constant;
pub mod error;
pub mod etag;
pub mod extract;
pub mod identity_routes;
pub mod metadata_filter;
pub mod query;
pub mod read_routes;
pub mod report_routes;
pub mod router;
pub mod routes;
pub mod server;
pub mod state;
pub mod token_routes;

pub use auth::{Caller, Scope};
pub use bootstrap::{BootstrapError, ensure_admin_token, get_admin_token_path};
pub use config::ServerConfig;
pub use error::ServerError;
pub use metadata_filter::{
    MetadataFilter, filter_graph, filter_node_lookup, matches_metadata_filters,
    parse_metadata_filters, parse_nodes_request_parameters,
};
pub use router::{build_openapi, build_openapi_router, build_router};
pub use state::{AppState, Clock, SystemClock};

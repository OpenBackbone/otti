//! HTTP server of Otti: the JSON API under `/v1`, backed by `otti-core`.
//!
//! This is the only crate that depends on `otti-core`. It serves JSON only and
//! has no HTML, WebSocket or TLS.

pub mod blocking;
pub mod cli;
pub mod config;
pub mod constant;
pub mod error;
pub mod router;
pub mod routes;
pub mod server;
pub mod state;

pub use config::ServerConfig;
pub use error::ServerError;
pub use router::{build_openapi, build_openapi_router, build_router};
pub use state::{AppState, Clock, SystemClock};

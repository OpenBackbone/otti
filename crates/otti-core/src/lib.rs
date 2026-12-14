//! Graph, storage and rules of Otti.
//!
//! Only `otti-server` may depend on this crate. It has no network code.

pub mod constant;
pub mod compose;
pub mod config;
pub mod graph;
pub mod ids;
pub mod model;
pub mod revision;
pub mod rules;
pub mod state;
pub mod store;

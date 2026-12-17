//! Graph, storage and rules of Otti.
//!
//! Only `otti-server` may depend on this crate. It has no network code.

pub mod change;
pub mod config;
pub mod constant;
pub mod graph;
pub mod identifiers;
pub mod identity;
pub mod labels;
pub mod model;
pub mod query;
pub mod references;
pub mod revision;
pub mod rules;
pub mod state;
pub mod store;
pub mod token;

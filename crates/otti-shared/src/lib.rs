//! Shared helpers of the Otti binaries and clients.
//!
//! This crate must never depend on `otti-core`; `otti-api` stays wire types
//! and must not depend on `otti-shared`.

pub mod constant;
#[cfg(feature = "http-client")]
pub mod http;
pub mod identity;
pub mod metadata;
pub mod private_file;
pub mod process;
pub mod query;

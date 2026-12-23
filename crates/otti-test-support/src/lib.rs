//! Scripted HTTP server for integration tests of the Otti binaries.

pub mod constant;
mod fake_server;

pub use fake_server::ScriptedHttpServer;

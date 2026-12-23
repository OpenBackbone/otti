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

/// Generates `byte_count` random bytes as lowercase hexadecimal text.
pub fn generate_lowercase_hex(byte_count: usize) -> Result<String, getrandom::Error> {
    let mut bytes = vec![0_u8; byte_count];
    getrandom::fill(&mut bytes)?;
    Ok(base16ct::lower::encode_string(&bytes))
}

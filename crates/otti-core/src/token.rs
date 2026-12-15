//! Token format, random generation and hashing helpers.

use base16ct::lower;
use getrandom::fill;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use otti_api::constant::{
    TOKEN_FIELD_SEPARATOR, TOKEN_ID_BYTES, TOKEN_ID_HEX_LENGTH, TOKEN_PREFIX, TOKEN_SECRET_BYTES,
    TOKEN_SECRET_HEX_LENGTH,
};

use crate::store::TokenRejection;

/// Token ID and secret parsed from a presented token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedToken {
    /// Token ID part.
    pub id: String,
    /// Secret part.
    pub secret: String,
}

/// Returns true when `value` is exactly `length` lowercase hex digits.
pub fn is_lowercase_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Generates `byte_count` random bytes as lowercase hex.
fn generate_hex_bytes(byte_count: usize) -> Result<String, getrandom::Error> {
    let mut bytes = vec![0_u8; byte_count];
    fill(&mut bytes)?;
    Ok(lower::encode_string(&bytes))
}

/// Parses a presented token in `otti_<id>_<secret>` format.
pub fn parse_presented_token(presented_token: &str) -> Result<ParsedToken, TokenRejection> {
    let Some(rest) = presented_token.strip_prefix(TOKEN_PREFIX) else {
        return Err(TokenRejection::Malformed);
    };
    let Some((id, secret)) = rest.split_once(TOKEN_FIELD_SEPARATOR) else {
        return Err(TokenRejection::Malformed);
    };
    let valid = is_lowercase_hex(id, TOKEN_ID_HEX_LENGTH)
        && is_lowercase_hex(secret, TOKEN_SECRET_HEX_LENGTH);
    if !valid {
        return Err(TokenRejection::Malformed);
    }
    Ok(ParsedToken {
        id: id.to_owned(),
        secret: secret.to_owned(),
    })
}

/// Compares two secret hashes in constant time.
pub fn compare_secret_hashes(left: &str, right: &str) -> subtle::Choice {
    left.as_bytes().ct_eq(right.as_bytes())
}

/// SHA-256 in lowercase hex of a token secret.
pub fn hash_token_secret(secret: &str) -> String {
    lower::encode_string(&Sha256::digest(secret.as_bytes()))
}

/// Generates a random token ID as lowercase hex.
pub fn generate_token_id() -> Result<String, getrandom::Error> {
    generate_hex_bytes(TOKEN_ID_BYTES)
}

/// Generates a random token secret as lowercase hex.
pub fn generate_token_secret() -> Result<String, getrandom::Error> {
    generate_hex_bytes(TOKEN_SECRET_BYTES)
}

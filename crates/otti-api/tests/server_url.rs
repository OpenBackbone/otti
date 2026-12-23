//! Server URL parsing.

mod common;

use common::constant::*;
use otti_api::{ServerUrlError, parse_server_url};
use otti_test_support::constant::{SYNTHETIC_SERVER_URL, UNSUPPORTED_SERVER_URL};
use url::Url;

#[test]
fn parse_server_url_accepts_http_and_https() {
    for value in [SYNTHETIC_SERVER_URL, LOOPBACK_SERVER_URL] {
        let parsed = parse_server_url(value).expect("valid server URL");
        assert_eq!(parsed, Url::parse(value).expect("expected URL"));
    }
}

#[test]
fn parse_server_url_rejects_unsupported_scheme() {
    let error = parse_server_url(UNSUPPORTED_SERVER_URL).expect_err("unsupported scheme");
    assert!(matches!(
        error,
        ServerUrlError::UnsupportedScheme { value } if value == UNSUPPORTED_SERVER_URL
    ));
}

#[test]
fn parse_server_url_rejects_invalid_url() {
    let error = parse_server_url(INVALID_SERVER_URL).expect_err("invalid server URL");
    assert!(matches!(
        error,
        ServerUrlError::Invalid { value, .. } if value == INVALID_SERVER_URL
    ));
}

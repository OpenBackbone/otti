//! Scripted HTTP server and helpers for integration tests.

pub mod constant;
mod fake_server;

use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use otti_api::constant::{
    AUTHORIZATION_BEARER_SCHEME, AUTHORIZATION_HEADER_NAME, AUTHORIZATION_HEADER_SEPARATOR,
};
use otti_shared::constant::PERMISSION_BITS_MASK;
use url::Url;

use crate::constant::{
    COMMAND_TEST_SHELL_ARGUMENTS, FAKE_SERVER_BIND_ADDRESS, HTTP_HEADER_NAME_VALUE_SEPARATOR,
    HTTP_HEADER_TERMINATOR, HTTP_SCHEME_PREFIX, TEST_URL_PASSWORD, TEST_URL_USERNAME,
};

pub use fake_server::ScriptedHttpServer;

/// Builds shell arguments that run `script` with
/// [`COMMAND_TEST_SHELL_PROGRAM`](crate::constant::COMMAND_TEST_SHELL_PROGRAM).
pub fn build_shell_script_arguments(script: &str) -> Vec<&str> {
    [COMMAND_TEST_SHELL_ARGUMENTS.as_slice(), &[script]].concat()
}

/// Returns the Unix permission bits of `path`.
pub fn get_mode(path: &Path) -> u32 {
    std::fs::metadata(path)
        .expect("path metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS_MASK
}

/// Writes `contents` to `path` and sets its Unix permission `mode`.
pub fn write_file_with_mode(path: &Path, contents: impl AsRef<[u8]>, mode: u32) {
    std::fs::write(path, contents).expect("write test file");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("set test file mode");
}

/// Asserts that `request` carries the bearer `token`.
pub fn assert_bearer_authorization(request: &str, token: &str) {
    let expected = [
        AUTHORIZATION_HEADER_NAME,
        HTTP_HEADER_NAME_VALUE_SEPARATOR,
        AUTHORIZATION_BEARER_SCHEME,
        AUTHORIZATION_HEADER_SEPARATOR,
        token,
    ]
    .concat();
    assert!(
        request.contains(&expected),
        "request must carry bearer token"
    );
}

/// Builds a URL to an unused local port with embedded credentials.
pub fn build_unreachable_url_with_credentials() -> Url {
    let listener = TcpListener::bind(FAKE_SERVER_BIND_ADDRESS).expect("bind unused port");
    let address = listener.local_addr().expect("unused port address");
    drop(listener);
    let address_text = address.to_string();
    let mut url =
        Url::parse(&[HTTP_SCHEME_PREFIX, address_text.as_str()].concat()).expect("server URL");
    url.set_username(TEST_URL_USERNAME).expect("set username");
    url.set_password(Some(TEST_URL_PASSWORD))
        .expect("set password");
    url
}

/// Returns the body of a raw HTTP request after its headers.
pub fn get_request_body(request: &str) -> &str {
    let terminator =
        std::str::from_utf8(HTTP_HEADER_TERMINATOR).expect("header terminator is UTF-8");
    request
        .split_once(terminator)
        .map(|(_, body)| body)
        .expect("request has body")
}

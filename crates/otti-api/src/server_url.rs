//! Server URL parsing shared by the Otti binaries.

use url::Url;

use crate::constant::{HTTP_SCHEME, HTTPS_SCHEME};

/// Error returned when a server URL is invalid or uses an unsupported scheme.
#[derive(Debug, thiserror::Error)]
pub enum ServerUrlError {
    /// The server URL could not be parsed.
    #[error("invalid server URL {value:?}: {source}")]
    Invalid {
        /// The invalid server URL text.
        value: String,
        /// The underlying URL parse error.
        #[source]
        source: url::ParseError,
    },
    /// The server URL uses a scheme other than HTTP or HTTPS.
    #[error("server URL {value:?} must use http or https")]
    UnsupportedScheme {
        /// The server URL text with the unsupported scheme.
        value: String,
    },
}

/// Parses `value` as a server URL and requires an HTTP or HTTPS scheme.
pub fn parse_server_url(value: &str) -> Result<Url, ServerUrlError> {
    let url = Url::parse(value).map_err(|source| ServerUrlError::Invalid {
        value: value.to_owned(),
        source,
    })?;
    match url.scheme() {
        HTTP_SCHEME | HTTPS_SCHEME => Ok(url),
        _ => Err(ServerUrlError::UnsupportedScheme {
            value: value.to_owned(),
        }),
    }
}

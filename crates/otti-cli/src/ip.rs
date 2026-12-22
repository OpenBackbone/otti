//! IP literal parsing shared by probes and host discovery.

use std::net::IpAddr;

/// Parses `raw` as an IPv4 or IPv6 literal without trimming or zone handling.
pub(crate) fn parse_ip_literal(raw: &str) -> Option<IpAddr> {
    raw.parse::<IpAddr>().ok()
}

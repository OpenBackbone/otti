//! MAC address normalization, parsed by the `macaddr` crate.

use macaddr::MacAddr6;

fn is_broadcast_or_multicast(mac: &MacAddr6) -> bool {
    mac.is_broadcast() || mac.is_multicast()
}

/// Canonical lowercase MAC address `aa:bb:cc:dd:ee:ff` for an address that can
/// identify a NIC.
pub fn normalize_mac_address(raw: &str) -> Option<String> {
    let mac: MacAddr6 = raw.parse().ok()?;
    if mac.is_nil() || is_broadcast_or_multicast(&mac) {
        return None;
    }
    // `macaddr` prints uppercase; Otti stores lowercase, like UUIDs.
    Some(mac.to_string().to_ascii_lowercase())
}

/// Returns whether `raw` parses as a broadcast or multicast MAC address.
pub fn is_broadcast_or_multicast_mac_address(raw: &str) -> bool {
    raw.parse::<MacAddr6>()
        .map(|mac| is_broadcast_or_multicast(&mac))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::normalize_mac_address;

    #[test]
    fn accepts_common_spellings() {
        for raw in [
            "02:00:00:AA:bb:01",
            "02-00-00-aa-bb-01",
            "0200.00aa.bb01",
            "020000aabb01",
        ] {
            assert_eq!(
                normalize_mac_address(raw).as_deref(),
                Some("02:00:00:aa:bb:01"),
                "{raw}"
            );
        }
    }

    #[test]
    fn rejects_unusable() {
        for raw in [
            "",
            "02:00:00:aa:bb",
            "zz:00:00:aa:bb:01",
            "00:00:00:00:00:00",
            "ff:ff:ff:ff:ff:ff",
            "01:00:5e:00:00:01",
        ] {
            assert_eq!(normalize_mac_address(raw), None, "{raw}");
        }
    }
}

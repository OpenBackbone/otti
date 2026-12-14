//! MAC address normalization, parsed by the `macaddr` crate.

use macaddr::MacAddr6;

/// Canonical form `aa:bb:cc:dd:ee:ff`.
///
/// Accepts what `MacAddr6::from_str` accepts (`:`, `-` or `.` separators, or
/// 12 bare hex digits, any case). Returns `None` for anything else and for
/// nil, broadcast and multicast addresses, which can't identify a NIC.
pub fn normalize_mac(raw: &str) -> Option<String> {
    let mac: MacAddr6 = raw.parse().ok()?;
    if mac.is_nil() || mac.is_broadcast() || mac.is_multicast() {
        return None;
    }
    // `macaddr` prints uppercase; Otti stores lowercase, like UUIDs.
    Some(mac.to_string().to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::normalize_mac;

    #[test]
    fn accepts_common_spellings() {
        for raw in [
            "02:00:00:AA:bb:01",
            "02-00-00-aa-bb-01",
            "0200.00aa.bb01",
            "020000aabb01",
        ] {
            assert_eq!(
                normalize_mac(raw).as_deref(),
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
            assert_eq!(normalize_mac(raw), None, "{raw}");
        }
    }
}

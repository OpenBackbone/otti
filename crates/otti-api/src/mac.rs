//! MAC address normalization.
//!
//! Hand-rolled: `mac_address` needs `nix` and can't deserialize, `macaddr`
//! is unmaintained since 2020 and prints uppercase. This is ~20 lines.

/// Canonical form `aa:bb:cc:dd:ee:ff`.
///
/// Accepts `:`, `-` or `.` separators or none, any case. Returns `None`
/// unless there are exactly 12 hex digits, and for all-zero, broadcast and
/// multicast addresses, which can't identify a NIC.
pub fn normalize_mac(raw: &str) -> Option<String> {
    let _ = raw;
    todo!()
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

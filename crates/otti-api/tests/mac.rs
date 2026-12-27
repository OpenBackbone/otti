//! MAC addresses normalize from common spellings and reject addresses that
//! can't identify a node.

use otti_api::normalize_mac_address;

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

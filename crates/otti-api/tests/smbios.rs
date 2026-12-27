//! SMBIOS system UUIDs normalize from every hypervisor spelling and expand to
//! both byte orders.

mod common;

use common::constant::{
    TEST_SMBIOS_UUID_ACCEPTED_INPUTS, TEST_SMBIOS_UUID_CANONICAL, TEST_SMBIOS_UUID_REJECTED_INPUTS,
    TEST_SMBIOS_UUID_SWAPPED, TEST_SMBIOS_UUID_VARIANTS,
};
use otti_api::{build_smbios_uuid_variants, normalize_smbios_uuid};

#[test]
fn accepts_uuid_spellings_and_prefixes() {
    for raw in TEST_SMBIOS_UUID_ACCEPTED_INPUTS {
        assert_eq!(
            normalize_smbios_uuid(raw).map(|uuid| uuid.to_string()),
            Some(TEST_SMBIOS_UUID_CANONICAL.to_owned()),
            "{raw}"
        );
    }
}

#[test]
fn rejects_placeholders_nil_max_and_malformed() {
    for raw in TEST_SMBIOS_UUID_REJECTED_INPUTS {
        assert_eq!(normalize_smbios_uuid(raw), None, "{raw}");
    }
}

#[test]
fn build_smbios_uuid_variants_returns_canonical_and_swapped() {
    let canonical = normalize_smbios_uuid(TEST_SMBIOS_UUID_CANONICAL).expect("accepted UUID");
    let variants = build_smbios_uuid_variants(canonical);
    assert_eq!(
        variants.map(|uuid| uuid.to_string()),
        TEST_SMBIOS_UUID_VARIANTS.map(str::to_owned)
    );

    let swapped = normalize_smbios_uuid(TEST_SMBIOS_UUID_SWAPPED).expect("accepted UUID");
    let swapped_variants = build_smbios_uuid_variants(swapped);
    assert_eq!(
        swapped_variants.map(|uuid| uuid.to_string()),
        [
            TEST_SMBIOS_UUID_SWAPPED.to_owned(),
            TEST_SMBIOS_UUID_CANONICAL.to_owned()
        ]
    );
}

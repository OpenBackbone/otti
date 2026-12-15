//! SMBIOS system UUID canonicalization for collectors.

use uuid::Uuid;

/// Canonical SMBIOS system UUID from a collector's raw value after removing
/// hypervisor prefixes and spaces; `None` for placeholders, malformed text,
/// nil and all-ones values.
pub fn normalize_smbios_uuid(raw: &str) -> Option<Uuid> {
    let _ = raw;
    todo!()
}

/// Canonical and first-three-fields byte-swapped forms of `uuid`, the two
/// spellings hypervisors report for one SMBIOS system UUID.
pub fn build_smbios_uuid_variants(uuid: Uuid) -> [Uuid; 2] {
    let _ = uuid;
    todo!()
}

#[cfg(test)]
mod tests {
    use super::{build_smbios_uuid_variants, normalize_smbios_uuid};
    use crate::constant::{
        TEST_SMBIOS_UUID_ACCEPTED_INPUTS, TEST_SMBIOS_UUID_CANONICAL,
        TEST_SMBIOS_UUID_REJECTED_INPUTS, TEST_SMBIOS_UUID_SWAPPED, TEST_SMBIOS_UUID_VARIANTS,
    };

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
}

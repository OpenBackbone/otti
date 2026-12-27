//! SMBIOS system UUID canonicalization for collectors.

use uuid::Uuid;

use crate::constant::{ALL_F_UUID, NIL_UUID, SMBIOS_UUID_PLACEHOLDERS, SMBIOS_UUID_PREFIXES};

/// Canonical SMBIOS system UUID from a collector's raw value after removing
/// hypervisor prefixes and spaces; `None` for placeholders, malformed text,
/// nil and all-ones values.
pub fn normalize_smbios_uuid(raw: &str) -> Option<Uuid> {
    let trimmed = raw.trim();
    let without_prefix = SMBIOS_UUID_PREFIXES
        .iter()
        .find_map(|prefix| trimmed.strip_prefix(prefix))
        .unwrap_or(trimmed);
    let is_placeholder = SMBIOS_UUID_PLACEHOLDERS
        .iter()
        .any(|placeholder| without_prefix.eq_ignore_ascii_case(placeholder));
    if is_placeholder {
        return None;
    }
    let compact: String = without_prefix
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    let uuid = Uuid::try_parse(&compact).ok()?;
    match uuid {
        NIL_UUID | ALL_F_UUID => None,
        _ => Some(uuid),
    }
}

/// Canonical and first-three-fields byte-swapped forms of `uuid`, the two
/// spellings hypervisors report for one SMBIOS system UUID.
pub fn build_smbios_uuid_variants(uuid: Uuid) -> [Uuid; 2] {
    let swapped = Uuid::from_bytes_le(*uuid.as_bytes());
    [uuid, swapped]
}

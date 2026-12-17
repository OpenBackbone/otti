UPDATE changes
SET expires_at = ?2, expires_at_unix_nanoseconds = ?3, lease_seconds = ?4
WHERE id = ?1

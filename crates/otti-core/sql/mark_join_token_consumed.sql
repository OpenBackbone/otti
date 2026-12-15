UPDATE tokens SET consumed_at = ?2
WHERE id = ?1 AND consumed_at IS NULL AND revoked_at IS NULL

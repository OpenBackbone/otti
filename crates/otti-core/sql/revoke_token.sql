UPDATE tokens SET revoked_at = COALESCE(revoked_at, ?2) WHERE id = ?1

UPDATE tokens SET revoked_at = ?2
WHERE reporter_id = ?1 AND scope = 'collect' AND revoked_at IS NULL

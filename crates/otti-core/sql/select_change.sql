SELECT id, intent, actor, owner_token_id, state, opened_at, expires_at,
       lease_seconds, closed_at, override_reason
FROM changes
WHERE id = ?1

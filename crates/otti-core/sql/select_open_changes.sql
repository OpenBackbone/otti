SELECT id, intent, actor, owner_token_id, state, opened_at, expires_at,
       lease_seconds, closed_at, override_reason
FROM changes
WHERE state = 'open'
ORDER BY id

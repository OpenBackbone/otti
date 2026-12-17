SELECT id, intent, actor, owner_token_id, state, opened_at, expires_at,
       lease_seconds, closed_at, override_reason, expires_at_unix_nanoseconds
FROM changes
WHERE state = 'open' AND expires_at_unix_nanoseconds > ?1
ORDER BY id

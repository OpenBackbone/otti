SELECT id, scope, reporter_id, created_at, expires_at, consumed_at, revoked_at
FROM tokens
ORDER BY created_at, id

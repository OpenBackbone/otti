SELECT expires_at
FROM tokens
WHERE scope = 'admin'
  AND revoked_at IS NULL
  AND consumed_at IS NULL

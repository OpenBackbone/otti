SELECT count(*) FROM tokens WHERE scope = 'admin' AND revoked_at IS NULL

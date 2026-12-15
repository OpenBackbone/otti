INSERT INTO tokens (
    id, secret_hash, scope, reporter_id, created_at, expires_at, consumed_at, revoked_at
)
VALUES (
    :id, :secret_hash, :scope, :reporter_id, :created_at, :expires_at, :consumed_at, :revoked_at
)

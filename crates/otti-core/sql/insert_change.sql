INSERT INTO changes (
    id, intent, actor, owner_token_id, state, opened_at, expires_at,
    lease_seconds, closed_at, override_reason, expires_at_unix_nanoseconds
)
VALUES (
    :id, :intent, :actor, :owner_token_id, :state, :opened_at, :expires_at,
    :lease_seconds, :closed_at, :override_reason, :expires_at_unix_nanoseconds
)

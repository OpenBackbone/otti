INSERT INTO changes (
    id, intent, actor, owner_token_id, state, opened_at, expires_at,
    lease_seconds, closed_at, override_reason
)
VALUES (
    :id, :intent, :actor, :owner_token_id, :state, :opened_at, :expires_at,
    :lease_seconds, :closed_at, :override_reason
)

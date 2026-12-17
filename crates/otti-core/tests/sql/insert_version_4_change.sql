INSERT INTO changes (
    id, intent, actor, owner_token_id, state, opened_at, expires_at,
    lease_seconds, closed_at, override_reason
)
VALUES (?1, ?2, ?3, ?4, 'open', ?5, ?6, ?7, NULL, NULL)

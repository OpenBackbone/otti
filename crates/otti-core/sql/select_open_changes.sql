-- `expires_at` is RFC 3339 text whose ordering is not chronological, so open
-- changes compare its clamped unix-nanosecond form. Clamping is monotonic, so
-- `>=` never excludes an active change whose expiry and `?1` both clamp to
-- i64::MAX; Rust derives the final open state from the text expiry.
SELECT id, intent, actor, owner_token_id, state, opened_at, expires_at,
       lease_seconds, closed_at, override_reason, expires_at_unix_nanoseconds
FROM changes
WHERE state = 'open' AND expires_at_unix_nanoseconds >= ?1
ORDER BY id

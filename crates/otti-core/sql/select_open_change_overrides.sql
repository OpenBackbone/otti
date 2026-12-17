-- `>=` matches the clamped-expiry conservatism of select_open_changes.
SELECT change_overrides.change_id, change_overrides.overridden_change_id
FROM change_overrides
JOIN changes ON changes.id = change_overrides.change_id
WHERE changes.state = 'open' AND changes.expires_at_unix_nanoseconds >= ?1
ORDER BY change_overrides.change_id, change_overrides.overridden_change_id

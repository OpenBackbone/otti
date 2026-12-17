SELECT change_overrides.change_id, change_overrides.overridden_change_id
FROM change_overrides
JOIN changes ON changes.id = change_overrides.change_id
WHERE changes.state = 'open'
ORDER BY change_overrides.change_id, change_overrides.overridden_change_id

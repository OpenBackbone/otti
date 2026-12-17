SELECT change_id, overridden_change_id
FROM change_overrides
WHERE change_id = ?1
ORDER BY overridden_change_id

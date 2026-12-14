SELECT reporter, instance_id, last_seen_at, last_sent_at, state_flag
FROM leases
ORDER BY reporter

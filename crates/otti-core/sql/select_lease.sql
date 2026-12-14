SELECT reporter, instance_id, superseded_instance_id, superseded_last_seen_at,
       last_seen_at, last_sent_at, state_flag, server_epoch
FROM leases
WHERE reporter = ?1

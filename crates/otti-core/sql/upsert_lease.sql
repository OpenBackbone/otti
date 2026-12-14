INSERT INTO leases (
    reporter, instance_id, superseded_instance_id, superseded_last_seen_at,
    last_seen_at, last_sent_at, state_flag, server_epoch
)
VALUES (
    :reporter, :instance_id, :superseded_instance_id, :superseded_last_seen_at,
    :last_seen_at, :last_sent_at, :state_flag, :server_epoch
)
ON CONFLICT (reporter) DO UPDATE SET
    instance_id = excluded.instance_id,
    superseded_instance_id = excluded.superseded_instance_id,
    superseded_last_seen_at = excluded.superseded_last_seen_at,
    last_seen_at = excluded.last_seen_at,
    last_sent_at = excluded.last_sent_at,
    state_flag = excluded.state_flag,
    server_epoch = excluded.server_epoch

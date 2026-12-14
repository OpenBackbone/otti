INSERT INTO identity_links (vm_reporter, host_reporter, local_id, decided_at)
VALUES (:vm_reporter, :host_reporter, :local_id, :decided_at)
ON CONFLICT (vm_reporter) DO UPDATE SET
    host_reporter = excluded.host_reporter,
    local_id = excluded.local_id,
    decided_at = excluded.decided_at

INSERT INTO identity_links (subject_reporter, host_reporter, child_key, decided_at)
VALUES (:subject_reporter, :host_reporter, :child_key, :decided_at)
ON CONFLICT (subject_reporter) DO UPDATE SET
    host_reporter = excluded.host_reporter,
    child_key = excluded.child_key,
    decided_at = excluded.decided_at

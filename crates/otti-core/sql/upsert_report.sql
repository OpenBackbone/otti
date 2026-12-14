INSERT INTO reports (reporter, body, hash, received_at)
VALUES (?1, ?2, ?3, ?4)
ON CONFLICT (reporter) DO UPDATE SET
    body = excluded.body,
    hash = excluded.hash,
    received_at = excluded.received_at

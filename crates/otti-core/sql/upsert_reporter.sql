INSERT INTO reporters (reporter, identity_hash, name)
VALUES (?1, ?2, ?3)
ON CONFLICT (reporter) DO UPDATE SET
    identity_hash = excluded.identity_hash,
    name = excluded.name

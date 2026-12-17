SELECT id, expires_at
FROM changes
WHERE expires_at_unix_nanoseconds IS NULL

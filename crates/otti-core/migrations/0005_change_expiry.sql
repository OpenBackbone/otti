-- Change expiry unix nanoseconds column (user_version = 5).
--
-- Adds `expires_at_unix_nanoseconds` to `changes` so open-change queries compare
-- expiry chronologically. `expires_at` stays the RFC 3339 text shown by the
-- API; the new column is backfilled from it in Rust after migration.
ALTER TABLE changes ADD COLUMN expires_at_unix_nanoseconds INTEGER;

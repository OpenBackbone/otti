-- Bounded change lease expiry (user_version = 5).
--
-- `expires_at` stays the RFC 3339 text shown by the API. Its text order is not
-- chronological when fractions differ in length, so open-change queries compare
-- `expires_at_unix_nanoseconds`, backfilled from `expires_at` in Rust.
ALTER TABLE changes ADD COLUMN expires_at_unix_nanoseconds INTEGER;

-- Change expiry unix nanoseconds column (user_version = 5).
--
-- Adds `expires_at_unix_nanoseconds` to `changes` so open-change queries compare
-- expiry chronologically; RFC 3339 text ordering is not chronological. The
-- value clamps to i64, so open-change queries compare with `>=` (monotonic
-- clamping never excludes an active change) and Rust derives the final state.
-- `expires_at` stays the RFC 3339 text shown by the API; the new column is
-- backfilled from it by the migration hook when this migration applies.
ALTER TABLE changes ADD COLUMN expires_at_unix_nanoseconds INTEGER;

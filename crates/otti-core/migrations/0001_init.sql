-- Initial Otti schema (user_version = 1).
--
-- Timestamps are RFC 3339 TEXT (UTC, e.g. '2026-12-14T10:00:00Z'), not unix
-- seconds: the format matches the wire `Timestamp` (time::serde::rfc3339) and
-- keeps sub-second precision. All lease expiry and skew comparisons are done
-- in Rust against the caller-supplied `now`, never with SQLite's clock.

-- One row per reporter that has ever sent a report. `reporter` is the stable
-- node identity; `identity_hash` is the derive_node_identity() hash behind it. In M1
-- the caller stamps the reporter and there is no separate hash input, so
-- identity_hash mirrors reporter; M2 tokens bind a reporter to its identity.
CREATE TABLE reporters (
    reporter TEXT PRIMARY KEY NOT NULL,
    identity_hash TEXT NOT NULL,
    name TEXT NOT NULL
);

-- Latest full report per reporter. `body` is the serialized otti_api::Report
-- (JSON TEXT); `hash` is otti_api::compute_snapshot_hash of that report.
CREATE TABLE reports (
    reporter TEXT PRIMARY KEY NOT NULL REFERENCES reporters (reporter) ON DELETE CASCADE,
    body TEXT NOT NULL,
    hash TEXT NOT NULL,
    received_at TEXT NOT NULL
);

-- One lease per reporter, renewed by heartbeats.
-- `superseded_instance_id` and `superseded_last_seen_at` remember the previous
-- agent instance so a late heartbeat from it within the TTL can flag a
-- conflict. `last_sent_at` is the reporter's clock from the latest accepted
-- heartbeat, used only for the clock.skew rule. `server_epoch` is an opaque
-- server generation counter reserved for restart-aware handling (0 in M1).
CREATE TABLE leases (
    reporter TEXT PRIMARY KEY NOT NULL,
    instance_id TEXT NOT NULL,
    superseded_instance_id TEXT,
    superseded_last_seen_at TEXT,
    last_seen_at TEXT NOT NULL,
    last_sent_at TEXT NOT NULL,
    state_flag TEXT NOT NULL DEFAULT 'none' CHECK (state_flag IN ('none', 'leaving', 'conflict')),
    server_epoch INTEGER NOT NULL DEFAULT 0
);

-- Confirmed VM reporter <-> host child links (identity decisions for the
-- no-UUID MAC proposal path). At most one decision per VM reporter.
CREATE TABLE identity_links (
    vm_reporter TEXT PRIMARY KEY NOT NULL,
    host_reporter TEXT NOT NULL,
    local_id TEXT NOT NULL,
    decided_at TEXT NOT NULL
);

-- Small key/value pairs (schema metadata, server state).
CREATE TABLE meta (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

-- Token storage (user_version = 2).
--
-- Only the SHA-256 hash of the secret is stored. `scope` is one of the
-- otti_api::TokenScope wire names. `reporter_id` binds a collect token to its
-- reporter and is NULL for every other scope. `consumed_at` is set once when a
-- single-use join token is exchanged; `revoked_at` is set when a token is
-- revoked and keeps its first value.
CREATE TABLE tokens (
    id TEXT PRIMARY KEY NOT NULL,
    secret_hash TEXT NOT NULL,
    scope TEXT NOT NULL CHECK (scope IN ('read', 'write', 'collect', 'admin', 'join')),
    reporter_id TEXT,
    created_at TEXT NOT NULL,
    expires_at TEXT,
    consumed_at TEXT,
    revoked_at TEXT
);

CREATE INDEX tokens_reporter_id_scope ON tokens (reporter_id, scope);

-- Coordination changes (user_version = 4).
--
-- A change reserves the blast radius of the nodes it touches until it is
-- closed, abandoned or its lease expires. `state` is the stored lifecycle
-- state; an expired open lease reads as abandoned without rewriting the row.
CREATE TABLE changes (
    id TEXT PRIMARY KEY NOT NULL,
    intent TEXT NOT NULL,
    actor TEXT NOT NULL,
    owner_token_id TEXT NOT NULL,
    state TEXT NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'closed', 'abandoned')),
    opened_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    lease_seconds INTEGER NOT NULL,
    closed_at TEXT,
    override_reason TEXT
);

-- Nodes one change touches, each with the text the caller used to name it.
CREATE TABLE change_nodes (
    change_id TEXT NOT NULL REFERENCES changes (id) ON DELETE CASCADE,
    node_id TEXT NOT NULL,
    touch_text TEXT NOT NULL,
    PRIMARY KEY (change_id, touch_text)
);

-- Open changes a change overrode when it opened.
CREATE TABLE change_overrides (
    change_id TEXT NOT NULL REFERENCES changes (id) ON DELETE CASCADE,
    overridden_change_id TEXT NOT NULL REFERENCES changes (id),
    PRIMARY KEY (change_id, overridden_change_id)
);

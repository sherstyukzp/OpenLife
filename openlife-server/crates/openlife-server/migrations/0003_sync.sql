CREATE TABLE sync_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id TEXT NOT NULL,
    device_id TEXT NOT NULL DEFAULT '',
    entity_type TEXT NOT NULL,
    entity_client_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    entity_version INTEGER NOT NULL,
    payload TEXT,
    mutation_id TEXT NOT NULL DEFAULT '',
    occurred_at TEXT NOT NULL
);

CREATE INDEX ix_sync_events_user_id ON sync_events (user_id, id);

CREATE TABLE idempotency_keys (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    mutation_id TEXT NOT NULL,
    cached_response TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE (user_id, mutation_id)
);

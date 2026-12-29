-- Chat transcript lines (user + assistant) belong to a channel.
-- channel_client_id is the client's channel id (Усе uses "use-inbox").
-- Mapping must survive push/pull. No LLM runs here.
CREATE TABLE channel_messages (
    id TEXT PRIMARY KEY NOT NULL,
    client_id TEXT NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    is_archived INTEGER NOT NULL DEFAULT 0,
    archived_at TEXT,
    version INTEGER NOT NULL DEFAULT 1,
    updated_by_device_id TEXT,
    channel_client_id TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'user',
    body TEXT NOT NULL,
    UNIQUE (user_id, client_id)
);

CREATE INDEX channel_messages_user_channel
    ON channel_messages (user_id, channel_client_id, created_at);

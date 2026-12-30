-- Drawer folders and channels. Messages already sync; these rows did not,
-- so a second device only saw Усе. Inbox (`use-inbox`) stays client-local.
CREATE TABLE workspace_folders (
    id TEXT PRIMARY KEY NOT NULL,
    client_id TEXT NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    is_archived INTEGER NOT NULL DEFAULT 0,
    archived_at TEXT,
    version INTEGER NOT NULL DEFAULT 1,
    updated_by_device_id TEXT,
    name TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_expanded INTEGER NOT NULL DEFAULT 1,
    UNIQUE (user_id, client_id)
);

CREATE INDEX workspace_folders_user ON workspace_folders (user_id);

CREATE TABLE workspace_channels (
    id TEXT PRIMARY KEY NOT NULL,
    client_id TEXT NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    is_archived INTEGER NOT NULL DEFAULT 0,
    archived_at TEXT,
    version INTEGER NOT NULL DEFAULT 1,
    updated_by_device_id TEXT,
    name TEXT NOT NULL,
    summary TEXT,
    tint TEXT NOT NULL DEFAULT 'green',
    symbol TEXT NOT NULL DEFAULT 'check',
    folder_client_id TEXT,
    is_inbox INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    UNIQUE (user_id, client_id)
);

CREATE INDEX workspace_channels_user ON workspace_channels (user_id, folder_client_id);

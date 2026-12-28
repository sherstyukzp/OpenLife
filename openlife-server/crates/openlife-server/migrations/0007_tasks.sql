CREATE TABLE tasks (
    id TEXT PRIMARY KEY NOT NULL,
    client_id TEXT NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    is_archived INTEGER NOT NULL DEFAULT 0,
    archived_at TEXT,
    version INTEGER NOT NULL DEFAULT 1,
    updated_by_device_id TEXT,
    title TEXT NOT NULL,
    notes TEXT,
    priority INTEGER NOT NULL DEFAULT 0,
    due_date TEXT,
    scheduled_date TEXT,
    start_time TEXT,
    end_time TEXT,
    completed_at TEXT,
    is_inbox INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    project_client_id TEXT,
    goal_client_id TEXT,
    UNIQUE (user_id, client_id)
);

CREATE INDEX tasks_user ON tasks (user_id);

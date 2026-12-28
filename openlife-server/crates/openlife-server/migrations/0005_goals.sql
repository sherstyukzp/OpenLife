CREATE TABLE goals (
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
    notes TEXT,
    icon_name TEXT,
    color_name TEXT,
    status TEXT NOT NULL DEFAULT 'active',
    start_date TEXT,
    target_date TEXT,
    progress_type TEXT NOT NULL DEFAULT 'tasks',
    progress_start_value REAL NOT NULL DEFAULT 0,
    progress_target_value REAL NOT NULL DEFAULT 100,
    progress_current_value REAL NOT NULL DEFAULT 0,
    progress_label TEXT,
    is_favorite INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    project_client_id TEXT,
    UNIQUE (user_id, client_id)
);

CREATE INDEX goals_user ON goals (user_id);

CREATE TABLE goal_progress_entries (
    id TEXT PRIMARY KEY NOT NULL,
    client_id TEXT NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    is_archived INTEGER NOT NULL DEFAULT 0,
    archived_at TEXT,
    version INTEGER NOT NULL DEFAULT 1,
    updated_by_device_id TEXT,
    goal_client_id TEXT NOT NULL,
    date TEXT NOT NULL,
    value REAL NOT NULL,
    note TEXT,
    UNIQUE (user_id, client_id)
);

CREATE INDEX goal_progress_goal ON goal_progress_entries (user_id, goal_client_id);

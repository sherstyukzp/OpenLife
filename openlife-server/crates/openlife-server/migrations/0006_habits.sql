CREATE TABLE habits (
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
    icon_name TEXT,
    color_name TEXT,
    notes TEXT,
    frequency_type TEXT NOT NULL DEFAULT 'weekly',
    frequency_days TEXT,
    frequency_month_days TEXT,
    frequency_interval INTEGER NOT NULL DEFAULT 1,
    goal_enabled INTEGER NOT NULL DEFAULT 0,
    goal_count REAL NOT NULL DEFAULT 1,
    goal_unit TEXT NOT NULL DEFAULT 'times',
    end_condition TEXT NOT NULL DEFAULT 'never',
    end_date TEXT,
    end_streak INTEGER,
    end_total_completions INTEGER,
    end_total_sum REAL,
    start_date TEXT,
    reminder_time TEXT,
    is_favorite INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    project_client_id TEXT,
    goal_client_id TEXT,
    UNIQUE (user_id, client_id)
);

CREATE INDEX habits_user ON habits (user_id);

CREATE TABLE habit_entries (
    id TEXT PRIMARY KEY NOT NULL,
    client_id TEXT NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    is_archived INTEGER NOT NULL DEFAULT 0,
    archived_at TEXT,
    version INTEGER NOT NULL DEFAULT 1,
    updated_by_device_id TEXT,
    habit_client_id TEXT NOT NULL,
    date TEXT NOT NULL,
    day TEXT NOT NULL,
    is_completed INTEGER NOT NULL DEFAULT 1,
    entry_status TEXT NOT NULL DEFAULT 'completed',
    value REAL,
    UNIQUE (user_id, client_id)
);

CREATE UNIQUE INDEX habit_entries_day
    ON habit_entries (user_id, habit_client_id, day)
    WHERE is_archived = 0;

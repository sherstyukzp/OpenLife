CREATE TABLE budget_books (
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
    is_default INTEGER NOT NULL DEFAULT 0,
    UNIQUE (user_id, client_id)
);

CREATE INDEX budget_books_user ON budget_books (user_id);
CREATE UNIQUE INDEX budget_books_single_default ON budget_books (user_id) WHERE is_default = 1 AND is_archived = 0;

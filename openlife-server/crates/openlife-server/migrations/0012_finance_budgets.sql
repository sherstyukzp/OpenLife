CREATE TABLE budgets (
    id TEXT PRIMARY KEY NOT NULL,
    client_id TEXT NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    is_archived INTEGER NOT NULL DEFAULT 0,
    archived_at TEXT,
    version INTEGER NOT NULL DEFAULT 1,
    updated_by_device_id TEXT,
    budget_book_id TEXT NOT NULL REFERENCES budget_books(id) ON DELETE CASCADE,
    category_id TEXT NOT NULL REFERENCES categories(id),
    name TEXT NOT NULL,
    amount_limit INTEGER NOT NULL,
    period_type TEXT NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT,
    UNIQUE (user_id, client_id),
    CHECK (amount_limit > 0),
    CHECK (period_type IN ('monthly', 'yearly', 'custom'))
);

CREATE INDEX budgets_book ON budgets (budget_book_id);

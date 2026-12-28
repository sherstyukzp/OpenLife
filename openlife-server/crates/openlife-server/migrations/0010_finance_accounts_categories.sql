CREATE TABLE accounts (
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
    name TEXT NOT NULL,
    type TEXT NOT NULL,
    currency TEXT NOT NULL DEFAULT 'UAH',
    initial_balance INTEGER NOT NULL DEFAULT 0,
    current_balance INTEGER NOT NULL DEFAULT 0,
    UNIQUE (user_id, client_id),
    CHECK (type IN ('cash', 'bank', 'credit', 'investment', 'other'))
);

CREATE INDEX accounts_book ON accounts (budget_book_id);

CREATE TABLE categories (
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
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    icon TEXT,
    color TEXT,
    UNIQUE (user_id, client_id),
    UNIQUE (budget_book_id, name, kind),
    CHECK (kind IN ('income', 'expense'))
);

CREATE INDEX categories_book ON categories (budget_book_id);

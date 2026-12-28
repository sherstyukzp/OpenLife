-- Balances are applied in Rust, not by SQL triggers.
CREATE TABLE transactions (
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
    account_id TEXT NOT NULL REFERENCES accounts(id),
    category_id TEXT REFERENCES categories(id) ON DELETE SET NULL,
    type TEXT NOT NULL,
    amount_minor INTEGER NOT NULL,
    currency TEXT NOT NULL DEFAULT 'UAH',
    note TEXT,
    transaction_date TEXT NOT NULL,
    transfer_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
    UNIQUE (user_id, client_id),
    CHECK (type IN ('income', 'expense', 'transfer')),
    CHECK (amount_minor > 0),
    CHECK (type <> 'transfer' OR category_id IS NULL),
    CHECK (type <> 'transfer' OR transfer_account_id IS NOT NULL),
    CHECK (type <> 'transfer' OR transfer_account_id <> account_id)
);

CREATE INDEX transactions_book ON transactions (budget_book_id);
CREATE INDEX transactions_account ON transactions (account_id);
CREATE INDEX transactions_date ON transactions (transaction_date);

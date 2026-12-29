-- Household/user LLM provider key. OpenLife never runs inference;
-- clients fetch this key and call the vendor (or a local model) themselves.
CREATE TABLE llm_keys (
    user_id TEXT PRIMARY KEY NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    base_url TEXT,
    model TEXT,
    api_key TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

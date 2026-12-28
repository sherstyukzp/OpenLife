ALTER TABLE users ADD COLUMN role TEXT NOT NULL DEFAULT 'member';

UPDATE users
SET role = 'admin'
WHERE id = (
    SELECT id FROM users ORDER BY created_at ASC, id ASC LIMIT 1
);

CREATE TABLE invites (
    id TEXT PRIMARY KEY NOT NULL,
    created_by_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    code TEXT NOT NULL UNIQUE,
    expires_at TEXT NOT NULL,
    consumed_at TEXT,
    consumed_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE INDEX invites_code ON invites (code);

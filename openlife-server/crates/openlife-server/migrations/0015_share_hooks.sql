-- Sharing ACL is not wired in v1. CRUD/sync/finance stay user_id = $auth.
-- This table and visibility columns exist so entity schemas are not migrated twice.

CREATE TABLE shares (
    id TEXT PRIMARY KEY NOT NULL,
    resource_type TEXT NOT NULL,
    resource_id TEXT NOT NULL,
    resource_client_id TEXT NOT NULL,
    owner_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    grantee_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    permission TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE (resource_type, resource_id, grantee_user_id)
);

ALTER TABLE projects ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private';
ALTER TABLE goals ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private';
ALTER TABLE habits ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private';
ALTER TABLE tasks ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private';
ALTER TABLE notes ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private';
ALTER TABLE budget_books ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private';

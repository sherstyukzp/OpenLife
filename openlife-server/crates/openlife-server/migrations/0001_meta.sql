-- Schema conventions. Timestamps are RFC 3339 TEXT written by the app.
CREATE TABLE schema_meta (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

INSERT INTO schema_meta (key, value) VALUES ('version_format', 'YYYY.MM.DD.HHMM');

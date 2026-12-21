PRAGMA foreign_keys = ON;

CREATE TABLE users (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    name          TEXT    NOT NULL COLLATE NOCASE UNIQUE,
    password_hash TEXT    NOT NULL,
    is_organizer  INTEGER NOT NULL DEFAULT 0,
    wish          TEXT    NOT NULL DEFAULT '',
    ready         INTEGER NOT NULL DEFAULT 0,
    viewed_at     TEXT,
    created_at    TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE sessions (
    token      TEXT    PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TEXT    NOT NULL
);

CREATE INDEX idx_sessions_user ON sessions(user_id);

-- One row per giver. receiver_id is never exposed to the organizer.
CREATE TABLE assignments (
    giver_id    INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    receiver_id INTEGER NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    created_at  TEXT    NOT NULL DEFAULT (datetime('now')),
    CHECK (giver_id <> receiver_id)
);

-- Singleton row holding global event state.
CREATE TABLE event (
    id                INTEGER PRIMARY KEY CHECK (id = 1),
    drawn_at          TEXT,
    registration_open INTEGER NOT NULL DEFAULT 1
);

INSERT INTO event (id) VALUES (1);

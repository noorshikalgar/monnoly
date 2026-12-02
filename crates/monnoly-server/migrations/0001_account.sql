-- The one account and its sessions. Moments in time are milliseconds since
-- 1970 (UTC). Monnoly is for one person: setup creates the only account.
CREATE TABLE users (
    id            TEXT PRIMARY KEY,
    username      TEXT NOT NULL UNIQUE,
    display_name  TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    locale        TEXT NOT NULL DEFAULT 'en',
    theme         TEXT NOT NULL DEFAULT 'system',
    created_at    INTEGER NOT NULL,
    tour_seen_at  INTEGER
) STRICT;

CREATE TABLE sessions (
    id           TEXT PRIMARY KEY,
    user_id      TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash   BLOB NOT NULL UNIQUE,
    user_agent   TEXT,
    created_at   INTEGER NOT NULL,
    expires_at   INTEGER NOT NULL,
    last_seen_at INTEGER NOT NULL
) STRICT;
CREATE INDEX sessions_user ON sessions (user_id);

-- Settings: currency, usual monthly income (paise), and the cushion: the
-- share of income (percent) that should be left over for a month to count
-- as bearable.
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT;
INSERT INTO settings (key, value) VALUES ('currency', 'INR'), ('income', '0'), ('cushion_pct', '10');

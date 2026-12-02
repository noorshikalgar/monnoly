-- Groups: how the month's list is split up (credit cards, home, savings...).
CREATE TABLE groups (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    icon       TEXT NOT NULL,
    color      TEXT NOT NULL,
    position   INTEGER NOT NULL,
    created_at INTEGER NOT NULL
) STRICT;

INSERT INTO groups (id, name, icon, color, position, created_at) VALUES
    ('cards',   'Credit cards',          'credit-card', '#4338ca', 0, 0),
    ('home',    'Home',                  'house',       '#c2410c', 1, 0),
    ('savings', 'Savings & investments', 'sprout',      '#15803d', 2, 0),
    ('bills',   'Bills',                 'zap',         '#b45309', 3, 0);

-- Regulars: payments that come back (every month, quarter, year). Each month
-- gets a row for every regular that falls in it.
--   varies = 0: the amount is the same every time.
--   varies = 1: the amount changes (electricity); a new month starts from
--               the latest amount, marked as an estimate.
CREATE TABLE regulars (
    id           TEXT PRIMARY KEY,
    group_id     TEXT NOT NULL REFERENCES groups (id),
    name         TEXT NOT NULL,
    note         TEXT,
    amount       INTEGER NOT NULL CHECK (amount >= 0),
    varies       INTEGER NOT NULL DEFAULT 0 CHECK (varies IN (0, 1)),
    due_day      INTEGER NOT NULL CHECK (due_day BETWEEN 1 AND 31),
    every_months INTEGER NOT NULL DEFAULT 1 CHECK (every_months IN (1, 2, 3, 6, 12)),
    start_month  TEXT NOT NULL,
    end_month    TEXT,
    created_at   INTEGER NOT NULL,
    updated_at   INTEGER NOT NULL
) STRICT;
CREATE INDEX regulars_group ON regulars (group_id);

-- Items: one row of one month's list. From a regular, or added just for
-- that month (regular_id NULL).
--   estimated = 1: the amount is a guess (copied forward), not the real bill.
--   touched   = 1: changed by hand, so edits to the regular leave it alone.
--   removed   = 1: a regular's row taken off this month's list (kept so it
--                  is not added back).
CREATE TABLE items (
    id           TEXT PRIMARY KEY,
    month        TEXT NOT NULL,
    group_id     TEXT NOT NULL REFERENCES groups (id),
    regular_id   TEXT REFERENCES regulars (id) ON DELETE SET NULL,
    name         TEXT NOT NULL,
    note         TEXT,
    amount       INTEGER NOT NULL CHECK (amount >= 0),
    due_day      INTEGER NOT NULL CHECK (due_day BETWEEN 1 AND 31),
    status       TEXT NOT NULL DEFAULT 'todo' CHECK (status IN ('todo', 'paid', 'adjusted', 'not_paid')),
    estimated    INTEGER NOT NULL DEFAULT 0 CHECK (estimated IN (0, 1)),
    touched      INTEGER NOT NULL DEFAULT 0 CHECK (touched IN (0, 1)),
    removed      INTEGER NOT NULL DEFAULT 0 CHECK (removed IN (0, 1)),
    carried_from TEXT,
    status_at    INTEGER,
    created_at   INTEGER NOT NULL,
    updated_at   INTEGER NOT NULL
) STRICT;
CREATE INDEX items_month ON items (month);
CREATE UNIQUE INDEX items_regular_month ON items (regular_id, month) WHERE regular_id IS NOT NULL;

-- Income for a month when it differs from the usual (settings.income).
CREATE TABLE month_income (
    month  TEXT PRIMARY KEY,
    amount INTEGER NOT NULL CHECK (amount >= 0)
) STRICT;

-- Other income: rent received, freelance, interest, a bonus. Added on top of
-- the main income. every_months 0 = once, in start_month; otherwise it comes
-- back every 1, 2, 3, 6 or 12 months from start_month, until end_month.
CREATE TABLE incomes (
    id           TEXT PRIMARY KEY,
    name         TEXT NOT NULL,
    note         TEXT,
    amount       INTEGER NOT NULL CHECK (amount > 0),
    every_months INTEGER NOT NULL DEFAULT 1 CHECK (every_months IN (0, 1, 2, 3, 6, 12)),
    start_month  TEXT NOT NULL,
    end_month    TEXT,
    created_at   INTEGER NOT NULL,
    updated_at   INTEGER NOT NULL
) STRICT;

-- Categories for day-to-day spending. Hidden ones keep their history.
CREATE TABLE spend_categories (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    icon       TEXT NOT NULL,
    color      TEXT NOT NULL,
    position   INTEGER NOT NULL,
    hidden     INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
    created_at INTEGER NOT NULL
) STRICT;

INSERT INTO spend_categories (id, name, icon, color, position, created_at) VALUES
    ('groceries', 'Groceries',     'shopping-cart', '#15803d', 0, 0),
    ('food',      'Food & dining', 'utensils',      '#c2410c', 1, 0),
    ('travel',    'Travel & fuel', 'car',           '#0369a1', 2, 0),
    ('shopping',  'Shopping',      'shopping-bag',  '#6d28d9', 3, 0),
    ('health',    'Health',        'heart-pulse',   '#be185d', 4, 0),
    ('fun',       'Fun & outings', 'film',          '#b45309', 5, 0),
    ('other',     'Other',         'receipt',       '#64748b', 6, 0);

-- Day-to-day spending: one row per thing bought.
CREATE TABLE spends (
    id          TEXT PRIMARY KEY,
    date        TEXT NOT NULL,
    category_id TEXT NOT NULL REFERENCES spend_categories (id),
    amount      INTEGER NOT NULL CHECK (amount > 0),
    note        TEXT,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
) STRICT;
CREATE INDEX spends_date ON spends (date);

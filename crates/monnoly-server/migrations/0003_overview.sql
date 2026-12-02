-- The usual income over time, so looking back uses the income a month really
-- had. A row means "from this month on, the usual income is this amount".
-- The first change also keeps the old amount under '0000-01' (all months
-- before). With no rows, the setting is the usual income for every month.
CREATE TABLE income_history (
    month  TEXT PRIMARY KEY,
    amount INTEGER NOT NULL CHECK (amount >= 0)
) STRICT;

-- Notes the person writes when looking back at a year.
CREATE TABLE reflections (
    year       INTEGER PRIMARY KEY,
    went_well  TEXT,
    surprised  TEXT,
    next_time  TEXT,
    updated_at INTEGER NOT NULL
) STRICT;

-- Chart colours that stay apart for colour-blind readers, when the starter
-- groups still have their first colours: cards take the brand plum, bills
-- move from amber (too close to Home's orange and Savings' green) to blue.
UPDATE groups SET color = '#6d28d9' WHERE id = 'cards' AND color = '#4338ca';
UPDATE groups SET color = '#0369a1' WHERE id = 'bills' AND color = '#b45309';

-- Starter group names that fit most households, not one person's list.
UPDATE groups SET name = 'Cards & loans' WHERE id = 'cards' AND name = 'Credit cards';
UPDATE groups SET name = 'Home & family' WHERE id = 'home' AND name = 'Home';
UPDATE groups SET name = 'Savings & insurance' WHERE id = 'savings' AND name = 'Savings & investments';
UPDATE groups SET name = 'Bills & utilities' WHERE id = 'bills' AND name = 'Bills';

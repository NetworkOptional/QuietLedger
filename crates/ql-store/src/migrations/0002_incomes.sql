CREATE TABLE incomes (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    amount_minor INTEGER NOT NULL DEFAULT 0,
    frequency TEXT NOT NULL DEFAULT 'MONTHLY',
    next_pay_date INTEGER NOT NULL DEFAULT 0,
    is_active INTEGER NOT NULL DEFAULT 1,
    ended_at INTEGER,
    notes TEXT NOT NULL DEFAULT '',
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL DEFAULT 0
);

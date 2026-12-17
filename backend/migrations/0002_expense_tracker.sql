-- Replaces the Jira-clone schema with the personal expense tracker.
-- NOTE: drops the projects/issues tables created by 0001. Demo data there is lost.

DROP TABLE IF EXISTS issues;
DROP TABLE IF EXISTS projects;

-- Spending categories. monthly_limit_cents is an optional recurring per-category budget.
CREATE TABLE categories (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id             UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    name                TEXT NOT NULL CHECK (char_length(name) BETWEEN 1 AND 50),
    monthly_limit_cents BIGINT CHECK (monthly_limit_cents IS NULL OR monthly_limit_cents > 0),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (user_id, name)
);

-- Amounts are stored in minor units (cents) as integers to avoid floating-point error.
CREATE TABLE expenses (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id      UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    category_id  UUID REFERENCES categories (id) ON DELETE SET NULL,
    amount_cents BIGINT NOT NULL CHECK (amount_cents > 0 AND amount_cents <= 100000000),
    spent_on     DATE NOT NULL,
    merchant     TEXT NOT NULL DEFAULT '' CHECK (char_length(merchant) <= 100),
    note         TEXT NOT NULL DEFAULT '' CHECK (char_length(note) <= 500),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX expenses_user_date_idx ON expenses (user_id, spent_on DESC);
CREATE INDEX expenses_user_category_idx ON expenses (user_id, category_id);

-- Total budget for one calendar month. `month` is always the first day of the month.
CREATE TABLE monthly_budgets (
    user_id      UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    month        DATE NOT NULL CHECK (EXTRACT(DAY FROM month) = 1),
    amount_cents BIGINT NOT NULL CHECK (amount_cents > 0),
    PRIMARY KEY (user_id, month)
);

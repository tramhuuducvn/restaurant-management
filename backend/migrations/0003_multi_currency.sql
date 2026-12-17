-- Multi-currency. Every expense, budget, and category limit carries a currency code.
-- Amounts stay integers in the currency's minor unit (cents for USD, dong for VND, yen for JPY).
-- Existing rows are assumed to be USD.

ALTER TABLE expenses ADD COLUMN currency TEXT NOT NULL DEFAULT 'USD'
    CHECK (currency IN ('USD', 'EUR', 'GBP', 'JPY', 'KRW', 'VND', 'SGD', 'THB', 'CNY', 'AUD', 'CAD'));
ALTER TABLE expenses ALTER COLUMN currency DROP DEFAULT;
CREATE INDEX expenses_user_currency_date_idx ON expenses (user_id, currency, spent_on);

-- A category limit is only meaningful with the currency it is expressed in.
ALTER TABLE categories ADD COLUMN limit_currency TEXT
    CHECK (limit_currency IN ('USD', 'EUR', 'GBP', 'JPY', 'KRW', 'VND', 'SGD', 'THB', 'CNY', 'AUD', 'CAD'));
UPDATE categories SET limit_currency = 'USD' WHERE monthly_limit_cents IS NOT NULL;
ALTER TABLE categories ADD CONSTRAINT categories_limit_currency_pair
    CHECK ((monthly_limit_cents IS NULL) = (limit_currency IS NULL));

-- One total budget per month per currency.
ALTER TABLE monthly_budgets ADD COLUMN currency TEXT NOT NULL DEFAULT 'USD'
    CHECK (currency IN ('USD', 'EUR', 'GBP', 'JPY', 'KRW', 'VND', 'SGD', 'THB', 'CNY', 'AUD', 'CAD'));
ALTER TABLE monthly_budgets ALTER COLUMN currency DROP DEFAULT;
ALTER TABLE monthly_budgets DROP CONSTRAINT monthly_budgets_pkey;
ALTER TABLE monthly_budgets ADD PRIMARY KEY (user_id, month, currency);

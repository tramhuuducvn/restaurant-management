-- Money you lent out or hold for someone else. Kept separate from expenses on purpose:
-- lending is not spending, so it must not change budgets or spending totals.

CREATE TABLE ledger_entries (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id        UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- 'lent': the counterparty owes you. 'held': the counterparty is holding your money.
    kind           TEXT NOT NULL CHECK (kind IN ('lent', 'held')),
    counterparty   TEXT NOT NULL CHECK (char_length(counterparty) BETWEEN 1 AND 100),
    currency       TEXT NOT NULL CHECK (currency IN ('USD', 'EUR', 'GBP', 'JPY', 'KRW', 'VND', 'SGD', 'THB', 'CNY', 'AUD', 'CAD')),
    amount_cents   BIGINT NOT NULL CHECK (amount_cents > 0),
    entry_date     DATE NOT NULL,
    note           TEXT NOT NULL DEFAULT '' CHECK (char_length(note) <= 500),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX ledger_entries_user_idx ON ledger_entries (user_id, entry_date DESC);

-- Repayments (for 'lent') or returns (for 'held'). The outstanding balance is amount minus these.
CREATE TABLE ledger_settlements (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    entry_id     UUID NOT NULL REFERENCES ledger_entries (id) ON DELETE CASCADE,
    amount_cents BIGINT NOT NULL CHECK (amount_cents > 0),
    settled_on   DATE NOT NULL,
    note         TEXT NOT NULL DEFAULT '' CHECK (char_length(note) <= 500),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX ledger_settlements_entry_idx ON ledger_settlements (entry_id);

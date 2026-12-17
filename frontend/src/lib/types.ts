export interface User {
  id: string
  email: string
  display_name: string
  created_at: string
}

export interface AuthResponse {
  token: string
  user: User
}

export interface Category {
  id: string
  name: string
  /** Optional recurring monthly limit, in minor units of `limit_currency`. */
  monthly_limit_cents: number | null
  limit_currency: string | null
}

export interface CategoryInput {
  name: string
  monthly_limit_cents: number | null
  limit_currency: string | null
}

/** `amount_cents` is in the minor unit of `currency` (cents for USD, dong for VND). */
export interface Expense {
  id: string
  amount_cents: number
  currency: string
  /** YYYY-MM-DD */
  spent_on: string
  merchant: string
  note: string
  category_id: string | null
  category_name: string | null
  created_at: string
}

export interface ExpenseInput {
  amount_cents: number
  currency: string
  spent_on: string
  category_id: string | null
  merchant: string
  note: string
}

export interface ExpenseFilter {
  from?: string
  to?: string
  category_id?: string
  currency?: string
  q?: string
  limit?: number
  offset?: number
}

export interface Budget {
  /** YYYY-MM */
  month: string
  currency: string
  amount_cents: number
}

export interface CategoryTotal {
  category_id: string
  name: string
  spent_cents: number
  /** Only set when the limit is in this block's currency. */
  limit_cents: number | null
}

export interface DayTotal {
  date: string
  spent_cents: number
}

/** Everything about one currency in one month. Currencies are never added together. */
export interface CurrencySummary {
  currency: string
  total_spent_cents: number
  budget_cents: number | null
  remaining_cents: number | null
  expense_count: number
  uncategorized_cents: number
  categories: CategoryTotal[]
  daily: DayTotal[]
}

export interface Summary {
  month: string
  currencies: CurrencySummary[]
}

export type LedgerKind = 'lent' | 'held'

export interface Settlement {
  id: string
  amount_cents: number
  /** YYYY-MM-DD */
  settled_on: string
  note: string
}

/** Money you lent out ('lent') or hold for someone else ('held'). Not spending. */
export interface LedgerEntry {
  id: string
  kind: LedgerKind
  counterparty: string
  currency: string
  amount_cents: number
  entry_date: string
  note: string
  created_at: string
  settled_cents: number
  outstanding_cents: number
  settlements: Settlement[]
}

export interface LedgerInput {
  kind: LedgerKind
  counterparty: string
  currency: string
  amount_cents: number
  entry_date: string
  note: string
}

export interface SettlementInput {
  amount_cents: number
  settled_on: string
  note: string
}

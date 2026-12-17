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
  /** Optional recurring monthly limit for this category, in cents. */
  monthly_limit_cents: number | null
}

export interface Expense {
  id: string
  amount_cents: number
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
  spent_on: string
  category_id: string | null
  merchant: string
  note: string
}

export interface CategoryInput {
  name: string
  monthly_limit_cents: number | null
}

export interface ExpenseFilter {
  from?: string
  to?: string
  category_id?: string
  q?: string
  limit?: number
  offset?: number
}

export interface Budget {
  /** YYYY-MM */
  month: string
  amount_cents: number | null
}

export interface CategoryTotal {
  category_id: string
  name: string
  spent_cents: number
  limit_cents: number | null
}

export interface DayTotal {
  date: string
  spent_cents: number
}

export interface Summary {
  month: string
  total_spent_cents: number
  budget_cents: number | null
  remaining_cents: number | null
  expense_count: number
  uncategorized_cents: number
  categories: CategoryTotal[]
  daily: DayTotal[]
}

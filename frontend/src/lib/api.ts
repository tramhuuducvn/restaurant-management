import type {
  AuthResponse,
  Budget,
  Category,
  CategoryInput,
  Expense,
  ExpenseFilter,
  ExpenseInput,
  LedgerEntry,
  LedgerInput,
  Settlement,
  SettlementInput,
  Summary,
  User,
} from './types'

const TOKEN_KEY = 'expense-tracker.token'

export class ApiError extends Error {
  readonly status: number

  constructor(status: number, message: string) {
    super(message)
    this.name = 'ApiError'
    this.status = status
  }
}

export function getToken(): string | null {
  return localStorage.getItem(TOKEN_KEY)
}

export function setToken(token: string | null): void {
  if (token === null) {
    localStorage.removeItem(TOKEN_KEY)
  } else {
    localStorage.setItem(TOKEN_KEY, token)
  }
}

/** Called when the server rejects a token that we thought was valid. */
let onUnauthorized: (() => void) | null = null

export function setUnauthorizedHandler(handler: (() => void) | null): void {
  onUnauthorized = handler
}

/** Builds a query string, skipping empty values. */
function query(params: Record<string, string | number | undefined | null>): string {
  const search = new URLSearchParams()
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== null && value !== '') search.set(key, String(value))
  }
  const text = search.toString()
  return text ? `?${text}` : ''
}

function authHeaders(hasBody: boolean): Record<string, string> {
  const headers: Record<string, string> = { Accept: 'application/json' }
  if (hasBody) headers['Content-Type'] = 'application/json'
  const token = getToken()
  if (token) headers.Authorization = `Bearer ${token}`
  return headers
}

function handleUnauthorized(status: number, hadToken: boolean): void {
  // A 401 on a request that carried a token means the session has expired.
  if (status === 401 && hadToken && onUnauthorized) onUnauthorized()
}

async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
  const headers = authHeaders(body !== undefined)
  const res = await fetch(`/api${path}`, {
    method,
    headers,
    body: body === undefined ? undefined : JSON.stringify(body),
  })

  if (res.status === 204) return undefined as T

  const data: unknown = await res.json().catch(() => null)
  if (!res.ok) {
    const message =
      data && typeof data === 'object' && 'error' in data && typeof data.error === 'string'
        ? data.error
        : res.statusText || 'request failed'
    handleUnauthorized(res.status, headers.Authorization !== undefined)
    throw new ApiError(res.status, message)
  }
  return data as T
}

export const api = {
  register: (input: { email: string; display_name: string; password: string }) =>
    request<AuthResponse>('POST', '/auth/register', input),

  login: (input: { email: string; password: string }) =>
    request<AuthResponse>('POST', '/auth/login', input),

  me: () => request<User>('GET', '/auth/me'),

  listCategories: () => request<Category[]>('GET', '/categories'),

  createCategory: (input: CategoryInput) => request<Category>('POST', '/categories', input),

  updateCategory: (id: string, input: CategoryInput) =>
    request<Category>('PUT', `/categories/${id}`, input),

  deleteCategory: (id: string) => request<void>('DELETE', `/categories/${id}`),

  listExpenses: (filter: ExpenseFilter = {}) =>
    request<Expense[]>('GET', `/expenses${query({ ...filter })}`),

  createExpense: (input: ExpenseInput) => request<Expense>('POST', '/expenses', input),

  updateExpense: (id: string, input: ExpenseInput) =>
    request<Expense>('PUT', `/expenses/${id}`, input),

  deleteExpense: (id: string) => request<void>('DELETE', `/expenses/${id}`),

  listBudgets: (month: string) => request<Budget[]>('GET', `/budgets/${month}`),

  setBudget: (month: string, currency: string, amountCents: number) =>
    request<Budget>('PUT', `/budgets/${month}/${currency}`, { amount_cents: amountCents }),

  deleteBudget: (month: string, currency: string) =>
    request<void>('DELETE', `/budgets/${month}/${currency}`),

  listLedger: (status: 'open' | 'settled' | 'all' = 'all') =>
    request<LedgerEntry[]>('GET', `/ledger${query({ status })}`),

  createLedger: (input: LedgerInput) => request<LedgerEntry>('POST', '/ledger', input),

  updateLedger: (id: string, input: LedgerInput) =>
    request<LedgerEntry>('PUT', `/ledger/${id}`, input),

  deleteLedger: (id: string) => request<void>('DELETE', `/ledger/${id}`),

  addSettlement: (entryId: string, input: SettlementInput) =>
    request<Settlement>('POST', `/ledger/${entryId}/settlements`, input),

  deleteSettlement: (entryId: string, settlementId: string) =>
    request<void>('DELETE', `/ledger/${entryId}/settlements/${settlementId}`),

  summary: (month: string) => request<Summary>('GET', `/summary${query({ month })}`),

  /** Downloads the filtered expenses as a CSV file via a temporary object URL. */
  async downloadExpensesCsv(filter: ExpenseFilter = {}): Promise<void> {
    const token = getToken()
    const res = await fetch(`/api/expenses/export.csv${query({ ...filter })}`, {
      headers: token ? { Authorization: `Bearer ${token}` } : {},
    })
    if (!res.ok) {
      handleUnauthorized(res.status, token !== null)
      throw new ApiError(res.status, 'export failed')
    }
    const url = URL.createObjectURL(await res.blob())
    const link = document.createElement('a')
    link.href = url
    link.download = 'expenses.csv'
    link.click()
    URL.revokeObjectURL(url)
  },
}

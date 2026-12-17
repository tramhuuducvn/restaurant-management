/**
 * Money and month helpers. Amounts are integers in the currency's minor unit
 * (cents for USD, dong for VND, yen for JPY). Floats never reach storage.
 * Keep CURRENCIES in sync with backend/src/currency.rs.
 */

export const CURRENCIES = [
  'USD',
  'EUR',
  'GBP',
  'JPY',
  'KRW',
  'VND',
  'SGD',
  'THB',
  'CNY',
  'AUD',
  'CAD',
] as const

const LAST_CURRENCY_KEY = 'expense-tracker.currency'

/** Number of decimal places for a currency, as the browser's Intl data knows it. */
export function minorDigits(code: string): number {
  return new Intl.NumberFormat('en', { style: 'currency', currency: code }).resolvedOptions()
    .maximumFractionDigits as number
}

const formatters = new Map<string, Intl.NumberFormat>()

export function formatMoney(minor: number, code: string): string {
  let formatter = formatters.get(code)
  if (!formatter) {
    formatter = new Intl.NumberFormat(undefined, { style: 'currency', currency: code })
    formatters.set(code, formatter)
  }
  return formatter.format(minor / 10 ** minorDigits(code))
}

/** Minor units as an editable decimal string, e.g. 1205 USD → "12.05", 150000 VND → "150000". */
export function toEditable(minor: number, code: string): string {
  const digits = minorDigits(code)
  return (minor / 10 ** digits).toFixed(digits)
}

/**
 * Parses a user-typed amount into minor units for the given currency.
 * "12.5" USD → 1250; "150000" VND → 150000; "150000.5" VND → null (no decimals allowed).
 * Returns null for zero, negatives, or too many decimal places.
 */
export function parseAmount(raw: string, code: string): number | null {
  const digits = minorDigits(code)
  const text = raw.trim().replace(',', '.')
  const pattern = digits === 0 ? /^(\d{1,12})$/ : /^(\d{1,12})(?:\.(\d{1,2}))?$/
  const match = pattern.exec(text)
  if (!match) return null
  const fraction = digits === 0 ? '' : (match[2] ?? '').padEnd(digits, '0')
  const minor = Number(match[1]) * 10 ** digits + (fraction === '' ? 0 : Number(fraction))
  return minor > 0 ? minor : null
}

/** The currency the user last picked, falling back to USD. */
export function lastCurrency(): string {
  const stored = localStorage.getItem(LAST_CURRENCY_KEY)
  return stored && (CURRENCIES as readonly string[]).includes(stored) ? stored : 'USD'
}

export function rememberCurrency(code: string): void {
  localStorage.setItem(LAST_CURRENCY_KEY, code)
}

/** Today's date as YYYY-MM-DD in local time. */
export function todayIso(now: Date = new Date()): string {
  return toIsoDate(now)
}

export function toIsoDate(date: Date): string {
  const y = date.getFullYear()
  const m = String(date.getMonth() + 1).padStart(2, '0')
  const d = String(date.getDate()).padStart(2, '0')
  return `${y}-${m}-${d}`
}

/** Current month as YYYY-MM. */
export function currentMonth(now: Date = new Date()): string {
  return todayIso(now).slice(0, 7)
}

/** Shifts a YYYY-MM string by a number of months. */
export function shiftMonth(month: string, delta: number): string {
  const [y, m] = month.split('-').map(Number)
  const index = y * 12 + (m - 1) + delta
  const year = Math.floor(index / 12)
  const mon = (index % 12) + 1
  return `${year}-${String(mon).padStart(2, '0')}`
}

/** First and last day (YYYY-MM-DD) of a YYYY-MM month. */
export function monthRange(month: string): { from: string; to: string } {
  const [y, m] = month.split('-').map(Number)
  const last = new Date(y, m, 0).getDate()
  return {
    from: `${month}-01`,
    to: `${month}-${String(last).padStart(2, '0')}`,
  }
}

/** Human label such as "December 2026". */
export function monthLabel(month: string): string {
  const [y, m] = month.split('-').map(Number)
  return new Date(y, m - 1, 1).toLocaleDateString(undefined, { month: 'long', year: 'numeric' })
}

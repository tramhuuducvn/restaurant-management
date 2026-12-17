/** Money and month helpers. Amounts are always integer cents; floats never reach storage. */

/** Display currency. Change this one constant to switch currency symbol and formatting. */
export const CURRENCY = 'USD'

const formatter = new Intl.NumberFormat(undefined, { style: 'currency', currency: CURRENCY })

export function formatMoney(cents: number): string {
  return formatter.format(cents / 100)
}

/**
 * Parses a user-typed amount such as "12", "12.5" or "12.50" into cents.
 * Returns null for anything that is not a positive amount with at most two decimals.
 */
export function parseAmount(raw: string): number | null {
  const text = raw.trim().replace(',', '.')
  const match = /^(\d{1,9})(?:\.(\d{1,2}))?$/.exec(text)
  if (!match) return null
  const cents = Number(match[1]) * 100 + Number((match[2] ?? '').padEnd(2, '0'))
  return cents > 0 ? cents : null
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

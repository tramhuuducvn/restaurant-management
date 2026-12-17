import { describe, expect, it } from 'vitest'
import { currentMonth, monthRange, parseAmount, shiftMonth } from './money'

describe('parseAmount', () => {
  it('converts typed amounts to cents', () => {
    expect(parseAmount('12')).toBe(1200)
    expect(parseAmount('12.5')).toBe(1250)
    expect(parseAmount('12.05')).toBe(1205)
    expect(parseAmount(' 3,40 ')).toBe(340)
  })

  it('rejects zero, negatives, and too many decimals', () => {
    expect(parseAmount('0')).toBeNull()
    expect(parseAmount('0.00')).toBeNull()
    expect(parseAmount('-5')).toBeNull()
    expect(parseAmount('1.234')).toBeNull()
    expect(parseAmount('')).toBeNull()
    expect(parseAmount('abc')).toBeNull()
  })
})

describe('month helpers', () => {
  it('shifts across year boundaries', () => {
    expect(shiftMonth('2026-12', 1)).toBe('2027-01')
    expect(shiftMonth('2027-01', -1)).toBe('2026-12')
    expect(shiftMonth('2026-03', -3)).toBe('2025-12')
  })

  it('returns the full month range including leap years', () => {
    expect(monthRange('2026-02')).toEqual({ from: '2026-02-01', to: '2026-02-28' })
    expect(monthRange('2028-02')).toEqual({ from: '2028-02-01', to: '2028-02-29' })
  })

  it('formats the current month as YYYY-MM', () => {
    expect(currentMonth(new Date(2026, 11, 17))).toBe('2026-12')
  })
})

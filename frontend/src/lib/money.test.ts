import { describe, expect, it } from 'vitest'
import { currentMonth, minorDigits, monthRange, parseAmount, shiftMonth, toEditable } from './money'

describe('minorDigits', () => {
  it('uses 0 decimals for yen, won, and dong, 2 otherwise', () => {
    expect(minorDigits('JPY')).toBe(0)
    expect(minorDigits('KRW')).toBe(0)
    expect(minorDigits('VND')).toBe(0)
    expect(minorDigits('USD')).toBe(2)
    expect(minorDigits('EUR')).toBe(2)
  })
})

describe('parseAmount', () => {
  it('converts two-decimal currencies to cents', () => {
    expect(parseAmount('12', 'USD')).toBe(1200)
    expect(parseAmount('12.5', 'USD')).toBe(1250)
    expect(parseAmount('12.05', 'USD')).toBe(1205)
    expect(parseAmount(' 3,40 ', 'EUR')).toBe(340)
  })

  it('treats zero-decimal currencies as whole units', () => {
    expect(parseAmount('150000', 'VND')).toBe(150000)
    expect(parseAmount('500', 'JPY')).toBe(500)
    expect(parseAmount('150000.5', 'VND')).toBeNull()
  })

  it('rejects zero, negatives, and too many decimals', () => {
    expect(parseAmount('0', 'USD')).toBeNull()
    expect(parseAmount('0.00', 'USD')).toBeNull()
    expect(parseAmount('-5', 'USD')).toBeNull()
    expect(parseAmount('1.234', 'USD')).toBeNull()
    expect(parseAmount('', 'USD')).toBeNull()
    expect(parseAmount('abc', 'VND')).toBeNull()
  })
})

describe('toEditable', () => {
  it('round-trips with parseAmount', () => {
    expect(toEditable(1205, 'USD')).toBe('12.05')
    expect(toEditable(150000, 'VND')).toBe('150000')
    expect(parseAmount(toEditable(1205, 'USD'), 'USD')).toBe(1205)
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

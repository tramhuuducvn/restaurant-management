import { describe, expect, it } from 'vitest'
import { requiresAuth, resolveRoute } from './router'

describe('resolveRoute', () => {
  it('maps known paths', () => {
    expect(resolveRoute('/')).toEqual({ name: 'dashboard' })
    expect(resolveRoute('/expenses/')).toEqual({ name: 'expenses' })
    expect(resolveRoute('/budgets')).toEqual({ name: 'budgets' })
    expect(resolveRoute('/login')).toEqual({ name: 'login' })
    expect(resolveRoute('/register')).toEqual({ name: 'register' })
  })

  it('falls back to not-found for unknown paths', () => {
    expect(resolveRoute('/projects')).toEqual({ name: 'not-found' })
    expect(resolveRoute('/nope')).toEqual({ name: 'not-found' })
  })
})

describe('requiresAuth', () => {
  it('protects the app pages but not the auth pages', () => {
    expect(requiresAuth({ name: 'dashboard' })).toBe(true)
    expect(requiresAuth({ name: 'expenses' })).toBe(true)
    expect(requiresAuth({ name: 'budgets' })).toBe(true)
    expect(requiresAuth({ name: 'login' })).toBe(false)
  })
})

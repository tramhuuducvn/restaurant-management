import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ApiError, api, setToken, setUnauthorizedHandler } from './api'

const store = new Map<string, string>()

beforeEach(() => {
  store.clear()
  vi.stubGlobal('localStorage', {
    getItem: (k: string) => store.get(k) ?? null,
    setItem: (k: string, v: string) => void store.set(k, v),
    removeItem: (k: string) => void store.delete(k),
  })
})

afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  setUnauthorizedHandler(null)
})

function mockFetch(status: number, body: unknown) {
  const fn = vi.fn(async (_input: string, _init?: RequestInit) =>
    new Response(body === undefined ? null : JSON.stringify(body), {
      status,
      headers: { 'Content-Type': 'application/json' },
    }),
  )
  vi.stubGlobal('fetch', fn)
  return fn
}

describe('api client', () => {
  it('sends the bearer token when one is stored', async () => {
    setToken('tok')
    const fetchMock = mockFetch(200, [])
    await api.listCategories()
    const init = fetchMock.mock.calls[0][1] as RequestInit
    expect((init.headers as Record<string, string>).Authorization).toBe('Bearer tok')
  })

  it('builds expense filter query strings and skips empty values', async () => {
    setToken('tok')
    const fetchMock = mockFetch(200, [])
    await api.listExpenses({ from: '2026-03-01', to: '2026-03-31', q: '', limit: 50, offset: 0 })
    const url = fetchMock.mock.calls[0][0]
    expect(url).toBe('/api/expenses?from=2026-03-01&to=2026-03-31&limit=50&offset=0')
  })

  it('throws ApiError with the server message on failure', async () => {
    setToken('tok')
    mockFetch(400, { error: 'amount must be greater than 0' })
    await expect(api.createExpense({
      amount_cents: 0,
      currency: 'USD',
      spent_on: '2026-03-01',
      category_id: null,
      merchant: '',
      note: '',
    })).rejects.toMatchObject({ status: 400, message: 'amount must be greater than 0' })
  })

  it('signals the session is expired on 401 when a token was sent', async () => {
    setToken('stale')
    mockFetch(401, { error: 'authentication required' })
    const onUnauthorized = vi.fn()
    setUnauthorizedHandler(onUnauthorized)
    const err = await api.summary('2026-03').catch((e: unknown) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect(onUnauthorized).toHaveBeenCalledOnce()
  })

  it('does not signal expiry on 401 for anonymous calls', async () => {
    mockFetch(401, { error: 'invalid credentials' })
    const onUnauthorized = vi.fn()
    setUnauthorizedHandler(onUnauthorized)
    await expect(api.login({ email: 'a@b.co', password: 'x' })).rejects.toBeInstanceOf(ApiError)
    expect(onUnauthorized).not.toHaveBeenCalled()
  })
})

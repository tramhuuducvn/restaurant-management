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
    setToken('abc')
    const fetchMock = mockFetch(200, { id: 'x' })
    await api.me()
    const init = fetchMock.mock.calls[0][1] as RequestInit
    expect((init.headers as Record<string, string>).Authorization).toBe('Bearer abc')
  })

  it('throws ApiError with the server message on failure', async () => {
    mockFetch(400, { error: 'title must be 1-200 characters' })
    await expect(api.createIssue('p', { title: '' })).rejects.toMatchObject({
      status: 400,
      message: 'title must be 1-200 characters',
    })
  })

  it('returns undefined for 204 responses', async () => {
    mockFetch(204, undefined)
    await expect(api.deleteIssue('i')).resolves.toBeUndefined()
  })

  it('signals session expiry on 401 when a token was sent', async () => {
    setToken('stale')
    mockFetch(401, { error: 'authentication required' })
    const onUnauthorized = vi.fn()
    setUnauthorizedHandler(onUnauthorized)
    await expect(api.me()).rejects.toBeInstanceOf(ApiError)
    expect(onUnauthorized).toHaveBeenCalledOnce()
  })
})

import { describe, expect, it } from 'vitest'
import { requiresAuth, resolveRoute } from './router'

describe('resolveRoute', () => {
  it('maps known paths', () => {
    expect(resolveRoute('/login')).toEqual({ name: 'login' })
    expect(resolveRoute('/register')).toEqual({ name: 'register' })
    expect(resolveRoute('/projects')).toEqual({ name: 'projects' })
    expect(resolveRoute('/')).toEqual({ name: 'projects' })
  })

  it('extracts a project id and ignores trailing slashes', () => {
    const id = '3f2b6c1e-8a2d-4b7e-9c1f-0a1b2c3d4e5f'
    expect(resolveRoute(`/projects/${id}/`)).toEqual({ name: 'board', projectId: id })
  })

  it('rejects malformed project ids', () => {
    expect(resolveRoute('/projects/not-a-uuid')).toEqual({ name: 'not-found' })
  })

  it('marks project pages as requiring auth', () => {
    expect(requiresAuth(resolveRoute('/projects'))).toBe(true)
    expect(requiresAuth(resolveRoute('/login'))).toBe(false)
  })
})

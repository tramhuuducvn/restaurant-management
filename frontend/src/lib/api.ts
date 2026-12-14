import type {
  AuthResponse,
  CreateIssueInput,
  Issue,
  Project,
  UpdateIssueInput,
  User,
} from './types'

const TOKEN_KEY = 'jira-clone.token'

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

async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
  const headers: Record<string, string> = { Accept: 'application/json' }
  if (body !== undefined) headers['Content-Type'] = 'application/json'

  const token = getToken()
  if (token) headers.Authorization = `Bearer ${token}`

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
    // A 401 on a request that carried a token means the session has expired.
    if (res.status === 401 && token && onUnauthorized) onUnauthorized()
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

  listProjects: () => request<Project[]>('GET', '/projects'),

  getProject: (id: string) => request<Project>('GET', `/projects/${id}`),

  createProject: (input: { key: string; name: string }) =>
    request<Project>('POST', '/projects', input),

  listIssues: (projectId: string) => request<Issue[]>('GET', `/projects/${projectId}/issues`),

  createIssue: (projectId: string, input: CreateIssueInput) =>
    request<Issue>('POST', `/projects/${projectId}/issues`, input),

  updateIssue: (id: string, patch: UpdateIssueInput) =>
    request<Issue>('PATCH', `/issues/${id}`, patch),

  deleteIssue: (id: string) => request<void>('DELETE', `/issues/${id}`),
}

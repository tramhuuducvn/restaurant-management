import { api, getToken, setToken, setUnauthorizedHandler } from './api'
import type { User } from './types'

/** Tracks the signed-in user. Token lives in localStorage; user is fetched on load. */
class Session {
  user = $state<User | null>(null)
  loading = $state(true)

  async init(): Promise<void> {
    setUnauthorizedHandler(() => this.clear())
    if (!getToken()) {
      this.loading = false
      return
    }
    try {
      this.user = await api.me()
    } catch {
      this.clear()
    } finally {
      this.loading = false
    }
  }

  async login(email: string, password: string): Promise<void> {
    const res = await api.login({ email, password })
    setToken(res.token)
    this.user = res.user
  }

  async register(email: string, displayName: string, password: string): Promise<void> {
    const res = await api.register({ email, display_name: displayName, password })
    setToken(res.token)
    this.user = res.user
  }

  logout(): void {
    this.clear()
  }

  private clear(): void {
    setToken(null)
    this.user = null
  }
}

export const session = new Session()

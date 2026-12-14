/** Route resolution is pure so it can be unit-tested without the DOM. */

export type Route =
  | { name: 'login' }
  | { name: 'register' }
  | { name: 'projects' }
  | { name: 'board'; projectId: string }
  | { name: 'not-found' }

export function resolveRoute(pathname: string): Route {
  const path = pathname.replace(/\/+$/, '') || '/'
  if (path === '/' || path === '/projects') return { name: 'projects' }
  if (path === '/login') return { name: 'login' }
  if (path === '/register') return { name: 'register' }

  const board = /^\/projects\/([0-9a-fA-F-]{36})$/.exec(path)
  if (board) return { name: 'board', projectId: board[1] }

  return { name: 'not-found' }
}

export function requiresAuth(route: Route): boolean {
  return route.name === 'projects' || route.name === 'board'
}

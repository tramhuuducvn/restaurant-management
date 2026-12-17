/** Route resolution is pure so it can be unit-tested without the DOM. */

export type Route =
  | { name: 'login' }
  | { name: 'register' }
  | { name: 'dashboard' }
  | { name: 'expenses' }
  | { name: 'budgets' }
  | { name: 'ledger' }
  | { name: 'not-found' }

export function resolveRoute(pathname: string): Route {
  const path = pathname.replace(/\/+$/, '') || '/'
  if (path === '/') return { name: 'dashboard' }
  if (path === '/expenses') return { name: 'expenses' }
  if (path === '/budgets') return { name: 'budgets' }
  if (path === '/ledger') return { name: 'ledger' }
  if (path === '/login') return { name: 'login' }
  if (path === '/register') return { name: 'register' }
  return { name: 'not-found' }
}

export function requiresAuth(route: Route): boolean {
  return route.name === 'dashboard' || route.name === 'expenses' || route.name === 'budgets' ||
    route.name === 'ledger'
}

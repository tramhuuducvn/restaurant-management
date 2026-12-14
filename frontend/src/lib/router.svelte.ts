import { resolveRoute } from './router'

/** Reactive current pathname, kept in sync with the browser history. */
class Location {
  pathname = $state(window.location.pathname)
}

export const location = new Location()

window.addEventListener('popstate', () => {
  location.pathname = window.location.pathname
})

export function navigate(to: string): void {
  if (to !== window.location.pathname) {
    window.history.pushState({}, '', to)
  }
  location.pathname = to
}

export const currentRoute = () => resolveRoute(location.pathname)

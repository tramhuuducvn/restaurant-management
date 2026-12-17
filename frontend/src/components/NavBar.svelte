<script lang="ts">
  import { navigate, currentRoute } from '../lib/router.svelte'
  import { session } from '../lib/session.svelte'

  const links = [
    { href: '/', label: 'Dashboard', name: 'dashboard' },
    { href: '/expenses', label: 'Expenses', name: 'expenses' },
    { href: '/budgets', label: 'Budgets', name: 'budgets' },
    { href: '/ledger', label: 'Lent & held', name: 'ledger' },
  ] as const

  function go(event: MouseEvent, href: string) {
    event.preventDefault()
    navigate(href)
  }

  function logout() {
    session.logout()
    navigate('/login')
  }
</script>

<header class="nav">
  <a class="brand" href="/" onclick={(e) => go(e, '/')}>Expense Tracker</a>
  <nav aria-label="Main">
    {#if session.user}
      {#each links as link (link.href)}
        <a
          href={link.href}
          onclick={(e) => go(e, link.href)}
          aria-current={currentRoute().name === link.name ? 'page' : undefined}>{link.label}</a
        >
      {/each}
      <span class="muted">{session.user.display_name}</span>
      <button type="button" class="ghost" onclick={logout}>Sign out</button>
    {/if}
  </nav>
</header>

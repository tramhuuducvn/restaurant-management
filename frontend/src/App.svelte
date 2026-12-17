<script lang="ts">
  import { onMount } from 'svelte'
  import NavBar from './components/NavBar.svelte'
  import AuthPage from './pages/AuthPage.svelte'
  import DashboardPage from './pages/DashboardPage.svelte'
  import ExpensesPage from './pages/ExpensesPage.svelte'
  import BudgetsPage from './pages/BudgetsPage.svelte'
  import LedgerPage from './pages/LedgerPage.svelte'
  import { currentRoute, navigate } from './lib/router.svelte'
  import { requiresAuth } from './lib/router'
  import { session } from './lib/session.svelte'

  const route = $derived(currentRoute())

  onMount(() => {
    void session.init()
  })

  // Route guards: send anonymous users to login, and signed-in users away from auth pages.
  $effect(() => {
    if (session.loading) return
    const r = route
    if (requiresAuth(r) && !session.user) {
      navigate('/login')
    } else if (session.user && (r.name === 'login' || r.name === 'register')) {
      navigate('/')
    } else if (r.name === 'not-found') {
      navigate('/')
    }
  })
</script>

{#if session.loading}
  <p class="center muted" role="status">Loading…</p>
{:else}
  <NavBar />
  <main id="main">
    {#if route.name === 'login'}
      <AuthPage mode="login" />
    {:else if route.name === 'register'}
      <AuthPage mode="register" />
    {:else if route.name === 'dashboard' && session.user}
      <DashboardPage />
    {:else if route.name === 'expenses' && session.user}
      <ExpensesPage />
    {:else if route.name === 'budgets' && session.user}
      <BudgetsPage />
    {:else if route.name === 'ledger' && session.user}
      <LedgerPage />
    {/if}
  </main>
{/if}

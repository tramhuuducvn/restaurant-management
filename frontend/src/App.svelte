<script lang="ts">
  import { onMount } from 'svelte'
  import NavBar from './components/NavBar.svelte'
  import AuthPage from './pages/AuthPage.svelte'
  import ProjectsPage from './pages/ProjectsPage.svelte'
  import BoardPage from './pages/BoardPage.svelte'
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
      navigate('/projects')
    } else if (r.name === 'not-found') {
      navigate('/projects')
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
    {:else if route.name === 'projects' && session.user}
      <ProjectsPage />
    {:else if route.name === 'board' && session.user}
      {#key route.projectId}
        <BoardPage projectId={route.projectId} />
      {/key}
    {/if}
  </main>
{/if}

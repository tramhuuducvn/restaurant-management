<script lang="ts">
  import { navigate } from '../lib/router.svelte'
  import { session } from '../lib/session.svelte'

  function logout() {
    session.logout()
    navigate('/login')
  }
</script>

<header class="nav">
  <a class="brand" href="/projects" onclick={(e) => { e.preventDefault(); navigate('/projects') }}>
    Jira Clone
  </a>
  <nav aria-label="Main">
    {#if session.user}
      <span class="muted">{session.user.display_name}</span>
      <button type="button" class="ghost" onclick={logout}>Sign out</button>
    {/if}
  </nav>
</header>

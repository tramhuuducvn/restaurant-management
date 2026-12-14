<script lang="ts">
  import { ApiError } from '../lib/api'
  import { navigate } from '../lib/router.svelte'
  import { session } from '../lib/session.svelte'

  let { mode }: { mode: 'login' | 'register' } = $props()

  let email = $state('')
  let displayName = $state('')
  let password = $state('')
  let error = $state<string | null>(null)
  let submitting = $state(false)

  const isRegister = $derived(mode === 'register')

  async function submit(event: SubmitEvent) {
    event.preventDefault()
    error = null
    submitting = true
    try {
      if (isRegister) {
        await session.register(email, displayName, password)
      } else {
        await session.login(email, password)
      }
      navigate('/projects')
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Something went wrong. Please try again.'
    } finally {
      submitting = false
    }
  }
</script>

<section class="card auth">
  <h1>{isRegister ? 'Create an account' : 'Sign in'}</h1>

  <form onsubmit={submit} novalidate>
    <label>
      Email
      <input type="email" autocomplete="email" bind:value={email} required />
    </label>

    {#if isRegister}
      <label>
        Display name
        <input type="text" autocomplete="name" bind:value={displayName} required maxlength="100" />
      </label>
    {/if}

    <label>
      Password
      <input
        type="password"
        autocomplete={isRegister ? 'new-password' : 'current-password'}
        bind:value={password}
        required
        minlength={isRegister ? 12 : undefined}
        maxlength="128"
      />
      {#if isRegister}
        <small class="muted">At least 12 characters.</small>
      {/if}
    </label>

    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}

    <button type="submit" disabled={submitting}>
      {submitting ? 'Please wait…' : isRegister ? 'Create account' : 'Sign in'}
    </button>
  </form>

  <p class="muted">
    {#if isRegister}
      Already have an account? <a href="/login" onclick={(e) => { e.preventDefault(); navigate('/login') }}>Sign in</a>
    {:else}
      New here? <a href="/register" onclick={(e) => { e.preventDefault(); navigate('/register') }}>Create an account</a>
    {/if}
  </p>
</section>

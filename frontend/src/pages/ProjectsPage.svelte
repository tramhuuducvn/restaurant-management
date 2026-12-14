<script lang="ts">
  import { onMount } from 'svelte'
  import { ApiError, api } from '../lib/api'
  import { navigate } from '../lib/router.svelte'
  import type { Project } from '../lib/types'

  let projects = $state<Project[]>([])
  let loading = $state(true)
  let loadError = $state<string | null>(null)

  let key = $state('')
  let name = $state('')
  let createError = $state<string | null>(null)
  let creating = $state(false)

  onMount(load)

  async function load() {
    loading = true
    loadError = null
    try {
      projects = await api.listProjects()
    } catch (err) {
      loadError = err instanceof ApiError ? err.message : 'Could not load projects.'
    } finally {
      loading = false
    }
  }

  async function create(event: SubmitEvent) {
    event.preventDefault()
    createError = null
    creating = true
    try {
      const project = await api.createProject({ key: key.trim().toUpperCase(), name })
      key = ''
      name = ''
      navigate(`/projects/${project.id}`)
    } catch (err) {
      createError = err instanceof ApiError ? err.message : 'Could not create project.'
    } finally {
      creating = false
    }
  }

  function open(id: string) {
    navigate(`/projects/${id}`)
  }
</script>

<section class="stack">
  <h1>Projects</h1>

  <div class="card">
    <h2>New project</h2>
    <form class="row" onsubmit={create}>
      <label>
        Key
        <input bind:value={key} maxlength="10" placeholder="DEMO" required />
      </label>
      <label class="grow">
        Name
        <input bind:value={name} maxlength="100" placeholder="Demo project" required />
      </label>
      <button type="submit" disabled={creating}>Create</button>
    </form>
    {#if createError}
      <p class="error" role="alert">{createError}</p>
    {/if}
  </div>

  {#if loading}
    <p class="muted" role="status">Loading projects…</p>
  {:else if loadError}
    <p class="error" role="alert">{loadError}</p>
  {:else if projects.length === 0}
    <p class="muted">No projects yet. Create one above.</p>
  {:else}
    <ul class="project-list">
      {#each projects as project (project.id)}
        <li>
          <button type="button" class="card project" onclick={() => open(project.id)}>
            <span class="badge">{project.key}</span>
            <span>{project.name}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<script lang="ts">
  import { onMount } from 'svelte'
  import IssueCard from '../components/IssueCard.svelte'
  import { ApiError, api } from '../lib/api'
  import { groupByStatus, withStatus } from '../lib/board'
  import { navigate } from '../lib/router.svelte'
  import {
    PRIORITIES,
    PRIORITY_LABELS,
    STATUSES,
    STATUS_LABELS,
    type Issue,
    type Priority,
    type Project,
    type Status,
  } from '../lib/types'

  let { projectId }: { projectId: string } = $props()

  let project = $state<Project | null>(null)
  let issues = $state<Issue[]>([])
  let loading = $state(true)
  let loadError = $state<string | null>(null)
  let actionError = $state<string | null>(null)

  let title = $state('')
  let description = $state('')
  let priority = $state<Priority>('medium')
  let creating = $state(false)

  const board = $derived(groupByStatus(issues))

  onMount(load)

  async function load() {
    loading = true
    loadError = null
    try {
      const [p, list] = await Promise.all([api.getProject(projectId), api.listIssues(projectId)])
      project = p
      issues = list
    } catch (err) {
      loadError = err instanceof ApiError && err.status === 404 ? 'Project not found.' : 'Could not load the board.'
    } finally {
      loading = false
    }
  }

  async function createIssue(event: SubmitEvent) {
    event.preventDefault()
    actionError = null
    creating = true
    try {
      const issue = await api.createIssue(projectId, {
        title,
        description,
        priority,
      })
      issues = [...issues, issue]
      title = ''
      description = ''
      priority = 'medium'
    } catch (err) {
      actionError = err instanceof ApiError ? err.message : 'Could not create the issue.'
    } finally {
      creating = false
    }
  }

  /** Optimistic status change: update the UI immediately, roll back if the server rejects it. */
  async function changeStatus(issue: Issue, status: Status) {
    if (issue.status === status) return
    const previous = issues
    issues = withStatus(issues, issue.id, status)
    actionError = null
    try {
      const updated = await api.updateIssue(issue.id, { status })
      issues = issues.map((i) => (i.id === updated.id ? updated : i))
    } catch (err) {
      issues = previous
      actionError = err instanceof ApiError ? err.message : 'Could not move the issue.'
    }
  }

  async function removeIssue(issue: Issue) {
    if (!confirm(`Delete ${issue.key}? This cannot be undone.`)) return
    actionError = null
    try {
      await api.deleteIssue(issue.id)
      issues = issues.filter((i) => i.id !== issue.id)
    } catch (err) {
      actionError = err instanceof ApiError ? err.message : 'Could not delete the issue.'
    }
  }

  function onDragStart(event: DragEvent, issue: Issue) {
    event.dataTransfer?.setData('text/plain', issue.id)
    if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move'
  }

  function onDrop(event: DragEvent, status: Status) {
    event.preventDefault()
    const id = event.dataTransfer?.getData('text/plain')
    const issue = issues.find((i) => i.id === id)
    if (issue) void changeStatus(issue, status)
  }
</script>

<section class="stack">
  <p><a href="/projects" onclick={(e) => { e.preventDefault(); navigate('/projects') }}>← All projects</a></p>

  {#if loading}
    <p class="muted" role="status">Loading board…</p>
  {:else if loadError}
    <p class="error" role="alert">{loadError}</p>
  {:else if project}
    <header class="board-header">
      <h1><span class="badge">{project.key}</span> {project.name}</h1>
    </header>

    <form class="card row" onsubmit={createIssue}>
      <label class="grow">
        Title
        <input bind:value={title} maxlength="200" required placeholder="What needs doing?" />
      </label>
      <label>
        Priority
        <select bind:value={priority}>
          {#each PRIORITIES as p (p)}
            <option value={p}>{PRIORITY_LABELS[p]}</option>
          {/each}
        </select>
      </label>
      <label class="grow">
        Description
        <input bind:value={description} maxlength="10000" placeholder="Optional" />
      </label>
      <button type="submit" disabled={creating || !title.trim()}>Add issue</button>
    </form>

    {#if actionError}
      <p class="error" role="alert">{actionError}</p>
    {/if}

    <div class="columns">
      {#each STATUSES as status (status)}
        <section
          class="column"
          aria-labelledby={`col-${status}`}
          ondragover={(e) => e.preventDefault()}
          ondrop={(e) => onDrop(e, status)}
        >
          <h2 id={`col-${status}`}>
            {STATUS_LABELS[status]} <span class="muted">({board[status].length})</span>
          </h2>
          {#each board[status] as issue (issue.id)}
            <IssueCard
              {issue}
              onDragStart={(e: DragEvent) => onDragStart(e, issue)}
              onStatusChange={(s: Status) => changeStatus(issue, s)}
              onDelete={() => removeIssue(issue)}
            />
          {:else}
            <p class="muted empty">Nothing here</p>
          {/each}
        </section>
      {/each}
    </div>
  {/if}
</section>

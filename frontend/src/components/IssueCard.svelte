<script lang="ts">
  import { PRIORITY_LABELS, STATUSES, STATUS_LABELS, type Issue, type Status } from '../lib/types'

  let {
    issue,
    onDragStart,
    onStatusChange,
    onDelete,
  }: {
    issue: Issue
    onDragStart: (event: DragEvent) => void
    onStatusChange: (status: Status) => void
    onDelete: () => void
  } = $props()
</script>

<article class="card issue" draggable="true" ondragstart={onDragStart} aria-label={`${issue.key} ${issue.title}`}>
  <div class="issue-head">
    <span class="badge">{issue.key}</span>
    <span class="priority priority-{issue.priority}">{PRIORITY_LABELS[issue.priority]}</span>
  </div>
  <p class="issue-title">{issue.title}</p>
  {#if issue.description}
    <p class="muted issue-desc">{issue.description}</p>
  {/if}
  <div class="issue-foot">
    <label class="sr-only" for={`status-${issue.id}`}>Status for {issue.key}</label>
    <select id={`status-${issue.id}`} value={issue.status} onchange={(e) => onStatusChange(e.currentTarget.value as Status)}>
      {#each STATUSES as s (s)}
        <option value={s}>{STATUS_LABELS[s]}</option>
      {/each}
    </select>
    <button type="button" class="ghost danger" onclick={onDelete}>Delete</button>
  </div>
</article>

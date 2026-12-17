<script lang="ts">
  import { api, ApiError } from '../lib/api'
  import { currentMonth, formatMoney, monthLabel, shiftMonth } from '../lib/money'
  import { navigate } from '../lib/router.svelte'
  import type { Summary } from '../lib/types'

  let month = $state(currentMonth())
  let summary = $state<Summary | null>(null)
  let error = $state<string | null>(null)
  let loading = $state(false)

  function pct(spent: number, limit: number | null): number {
    return limit ? Math.min(100, (spent / limit) * 100) : 0
  }

  // Reload whenever the selected month changes; ignore responses for stale months.
  $effect(() => {
    const requested = month
    loading = true
    error = null
    api
      .summary(requested)
      .then((s) => {
        if (requested === month) summary = s
      })
      .catch((err: unknown) => {
        if (requested === month) error = err instanceof ApiError ? err.message : 'Could not load summary.'
      })
      .finally(() => {
        if (requested === month) loading = false
      })
  })
</script>

<section class="stack">
  <div class="section-title">
    <h1>Overview</h1>
    <div class="month-nav">
      <button type="button" class="ghost" aria-label="Previous month" onclick={() => (month = shiftMonth(month, -1))}>‹</button>
      <strong>{monthLabel(month)}</strong>
      <button type="button" class="ghost" aria-label="Next month" onclick={() => (month = shiftMonth(month, 1))}>›</button>
      <button type="button" class="ghost" onclick={() => (month = currentMonth())}>Today</button>
    </div>
  </div>

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  {#if summary}
    {#if summary.currencies.length === 0}
      <p class="muted">No spending or budgets for this month yet.</p>
    {/if}

    {#each summary.currencies as block (block.currency)}
      {@const overBudget = block.remaining_cents !== null && block.remaining_cents < 0}
      {@const budgetUsed = block.budget_cents ? Math.min(100, (block.total_spent_cents / block.budget_cents) * 100) : 0}
      <h2 class="currency-heading">{block.currency}</h2>

      <div class="stat-grid">
        <div class="card">
          <div class="stat-label">Spent</div>
          <div class="stat-value">{formatMoney(block.total_spent_cents, block.currency)}</div>
          <div class="muted">{block.expense_count} expense{block.expense_count === 1 ? '' : 's'}</div>
        </div>

        <div class="card">
          <div class="stat-label">Monthly budget</div>
          {#if block.budget_cents !== null}
            <div class="stat-value">{formatMoney(block.budget_cents, block.currency)}</div>
            <div class="bar" class:over={overBudget} aria-label="Budget used">
              <span style="width: {budgetUsed}%"></span>
            </div>
          {:else}
            <div class="stat-value muted">Not set</div>
            <button type="button" class="ghost" onclick={() => navigate('/budgets')}>Set a budget</button>
          {/if}
        </div>

        <div class="card">
          <div class="stat-label">{overBudget ? 'Over budget by' : 'Remaining'}</div>
          {#if block.remaining_cents !== null}
            <div class="stat-value" class:negative={overBudget}>
              {formatMoney(Math.abs(block.remaining_cents), block.currency)}
            </div>
          {:else}
            <div class="stat-value muted">—</div>
          {/if}
        </div>
      </div>

      <div class="grid-2">
        <section class="card stack-sm">
          <h2>By category</h2>
          <table class="table">
            <thead>
              <tr>
                <th>Category</th>
                <th class="num">Spent</th>
                <th class="num">Limit</th>
                <th style="width: 30%">Usage</th>
              </tr>
            </thead>
            <tbody>
              {#each block.categories as cat (cat.category_id)}
                <tr>
                  <td>
                    {cat.name}
                    {#if cat.limit_cents !== null && cat.spent_cents > cat.limit_cents}
                      <span class="flag">over</span>
                    {/if}
                  </td>
                  <td class="num">{formatMoney(cat.spent_cents, block.currency)}</td>
                  <td class="num">
                    {cat.limit_cents !== null ? formatMoney(cat.limit_cents, block.currency) : '—'}
                  </td>
                  <td>
                    {#if cat.limit_cents !== null}
                      <div
                        class="bar"
                        class:over={cat.spent_cents > cat.limit_cents}
                        role="progressbar"
                        aria-valuenow={Math.round(pct(cat.spent_cents, cat.limit_cents))}
                        aria-valuemin="0"
                        aria-valuemax="100"
                        aria-label="{cat.name} limit used"
                      >
                        <span style="width: {pct(cat.spent_cents, cat.limit_cents)}%"></span>
                      </div>
                    {/if}
                  </td>
                </tr>
              {/each}
              {#if block.uncategorized_cents > 0}
                <tr>
                  <td class="muted">Uncategorized</td>
                  <td class="num">{formatMoney(block.uncategorized_cents, block.currency)}</td>
                  <td class="num">—</td>
                  <td></td>
                </tr>
              {/if}
            </tbody>
          </table>
        </section>

        <section class="card stack-sm">
          <h2>Daily spending</h2>
          {#if block.daily.length === 0}
            <p class="muted">Nothing spent in {block.currency} this month.</p>
          {:else}
            {@const maxDaily = Math.max(1, ...block.daily.map((d) => d.spent_cents))}
            {#each block.daily as day (day.date)}
              <div class="day-row">
                <span class="muted">{day.date.slice(5)}</span>
                <div class="bar"><span style="width: {(day.spent_cents / maxDaily) * 100}%"></span></div>
                <span class="num">{formatMoney(day.spent_cents, block.currency)}</span>
              </div>
            {/each}
          {/if}
        </section>
      </div>
    {/each}
  {:else if loading}
    <p class="muted" role="status">Loading…</p>
  {/if}
</section>

<script lang="ts">
  import { api, ApiError } from '../lib/api'
  import { currentMonth, monthLabel, parseAmount, shiftMonth } from '../lib/money'
  import type { Category } from '../lib/types'

  let month = $state(currentMonth())
  let budgetText = $state('')
  let budgetSet = $state(false)
  let budgetError = $state<string | null>(null)

  let categories = $state<Category[]>([])
  let categoryError = $state<string | null>(null)
  let newName = $state('')
  let newLimitText = $state('')
  /** Per-category limit inputs, keyed by category id. */
  let limitDrafts = $state<Record<string, string>>({})

  function describe(err: unknown, fallback: string): string {
    return err instanceof ApiError ? err.message : fallback
  }

  // Load the total budget for the selected month.
  $effect(() => {
    const requested = month
    budgetError = null
    api
      .getBudget(requested)
      .then((b) => {
        if (requested !== month) return
        budgetSet = b.amount_cents !== null
        budgetText = b.amount_cents !== null ? (b.amount_cents / 100).toFixed(2) : ''
      })
      .catch((err: unknown) => {
        if (requested === month) budgetError = describe(err, 'Could not load the budget.')
      })
  })

  async function loadCategories() {
    try {
      categories = await api.listCategories()
      limitDrafts = Object.fromEntries(
        categories.map((c) => [c.id, c.monthly_limit_cents !== null ? (c.monthly_limit_cents / 100).toFixed(2) : '']),
      )
    } catch (err) {
      categoryError = describe(err, 'Could not load categories.')
    }
  }

  $effect(() => {
    void loadCategories()
  })

  async function saveBudget(event: SubmitEvent) {
    event.preventDefault()
    budgetError = null
    const cents = parseAmount(budgetText)
    if (cents === null) {
      budgetError = 'Enter an amount greater than 0 with at most two decimals.'
      return
    }
    try {
      await api.setBudget(month, cents)
      budgetSet = true
    } catch (err) {
      budgetError = describe(err, 'Could not save the budget.')
    }
  }

  async function removeBudget() {
    budgetError = null
    try {
      await api.deleteBudget(month)
      budgetSet = false
      budgetText = ''
    } catch (err) {
      budgetError = describe(err, 'Could not remove the budget.')
    }
  }

  /** Parses an optional limit field: empty means "no limit". Returns undefined on invalid input. */
  function parseLimit(text: string): number | null | undefined {
    if (text.trim() === '') return null
    return parseAmount(text) ?? undefined
  }

  async function addCategory(event: SubmitEvent) {
    event.preventDefault()
    categoryError = null
    const limit = parseLimit(newLimitText)
    if (!newName.trim()) {
      categoryError = 'Enter a category name.'
      return
    }
    if (limit === undefined) {
      categoryError = 'Limit must be an amount greater than 0.'
      return
    }
    try {
      await api.createCategory({ name: newName.trim(), monthly_limit_cents: limit })
      newName = ''
      newLimitText = ''
      await loadCategories()
    } catch (err) {
      categoryError = describe(err, 'Could not add the category.')
    }
  }

  async function saveLimit(cat: Category) {
    categoryError = null
    const limit = parseLimit(limitDrafts[cat.id] ?? '')
    if (limit === undefined) {
      categoryError = `Limit for ${cat.name} must be an amount greater than 0.`
      return
    }
    try {
      await api.updateCategory(cat.id, { name: cat.name, monthly_limit_cents: limit })
      await loadCategories()
    } catch (err) {
      categoryError = describe(err, 'Could not save the limit.')
    }
  }

  async function renameCategory(cat: Category) {
    const name = prompt('New name', cat.name)?.trim()
    if (!name || name === cat.name) return
    categoryError = null
    try {
      await api.updateCategory(cat.id, { name, monthly_limit_cents: cat.monthly_limit_cents })
      await loadCategories()
    } catch (err) {
      categoryError = describe(err, 'Could not rename the category.')
    }
  }

  async function deleteCategory(cat: Category) {
    if (!confirm(`Delete "${cat.name}"? Its expenses will become uncategorized.`)) return
    categoryError = null
    try {
      await api.deleteCategory(cat.id)
      await loadCategories()
    } catch (err) {
      categoryError = describe(err, 'Could not delete the category.')
    }
  }
</script>

<section class="stack">
  <div class="section-title">
    <h1>Budgets</h1>
    <div class="month-nav">
      <button type="button" class="ghost" aria-label="Previous month" onclick={() => (month = shiftMonth(month, -1))}>‹</button>
      <strong>{monthLabel(month)}</strong>
      <button type="button" class="ghost" aria-label="Next month" onclick={() => (month = shiftMonth(month, 1))}>›</button>
    </div>
  </div>

  <form class="card row" onsubmit={saveBudget} novalidate>
    <label>
      Total budget for this month
      <input type="text" inputmode="decimal" placeholder="e.g. 2000.00" bind:value={budgetText} style="width: 12rem" />
    </label>
    <button type="submit">{budgetSet ? 'Update budget' : 'Set budget'}</button>
    {#if budgetSet}
      <button type="button" class="ghost danger" onclick={removeBudget}>Remove</button>
    {/if}
    {#if budgetError}
      <p class="error grow" role="alert">{budgetError}</p>
    {/if}
  </form>

  <section class="card stack-sm">
    <h2>Categories</h2>
    <p class="muted">A category limit applies to every month. Leave it empty for no limit.</p>

    {#if categoryError}
      <p class="error" role="alert">{categoryError}</p>
    {/if}

    <form class="row" onsubmit={addCategory} novalidate>
      <label>
        Name
        <input type="text" bind:value={newName} maxlength="50" placeholder="e.g. Coffee" />
      </label>
      <label>
        Monthly limit
        <input type="text" inputmode="decimal" bind:value={newLimitText} placeholder="optional" style="width: 9rem" />
      </label>
      <button type="submit">Add category</button>
    </form>

    <table class="table">
      <thead>
        <tr>
          <th>Name</th>
          <th>Monthly limit</th>
          <th><span class="sr-only">Actions</span></th>
        </tr>
      </thead>
      <tbody>
        {#each categories as cat (cat.id)}
          <tr>
            <td>{cat.name}</td>
            <td>
              <div class="row" style="gap: 0.4rem">
                <input
                  type="text"
                  inputmode="decimal"
                  aria-label="Monthly limit for {cat.name}"
                  bind:value={limitDrafts[cat.id]}
                  style="width: 8rem"
                />
                <button type="button" class="ghost" onclick={() => saveLimit(cat)}>Save</button>
              </div>
            </td>
            <td>
              <div class="actions">
                <button type="button" class="ghost" onclick={() => renameCategory(cat)}>Rename</button>
                <button type="button" class="ghost danger" onclick={() => deleteCategory(cat)}>Delete</button>
              </div>
            </td>
          </tr>
        {:else}
          <tr><td colspan="3" class="muted">No categories yet.</td></tr>
        {/each}
      </tbody>
    </table>
  </section>
</section>

<script lang="ts">
  import { api, ApiError } from '../lib/api'
  import {
    CURRENCIES,
    currentMonth,
    formatMoney,
    lastCurrency,
    monthLabel,
    parseAmount,
    rememberCurrency,
    shiftMonth,
    toEditable,
  } from '../lib/money'
  import type { Budget, Category } from '../lib/types'

  let month = $state(currentMonth())
  let budgets = $state<Budget[]>([])
  let budgetError = $state<string | null>(null)
  let budgetCurrency = $state(lastCurrency())
  let budgetAmountText = $state('')

  let categories = $state<Category[]>([])
  let categoryError = $state<string | null>(null)
  let newName = $state('')
  let newLimitText = $state('')
  let newLimitCurrency = $state(lastCurrency())
  /** Per-category limit inputs, keyed by category id. */
  let limitDrafts = $state<Record<string, string>>({})
  let limitCurrencyDrafts = $state<Record<string, string>>({})

  function describe(err: unknown, fallback: string): string {
    return err instanceof ApiError ? err.message : fallback
  }

  function amountHint(code: string): string {
    return ['JPY', 'KRW', 'VND'].includes(code) ? 'whole numbers' : 'at most two decimals'
  }

  // Load the budgets for the selected month.
  $effect(() => {
    const requested = month
    budgetError = null
    api
      .listBudgets(requested)
      .then((rows) => {
        if (requested === month) budgets = rows
      })
      .catch((err: unknown) => {
        if (requested === month) budgetError = describe(err, 'Could not load budgets.')
      })
  })

  async function loadCategories() {
    try {
      categories = await api.listCategories()
      limitDrafts = Object.fromEntries(
        categories.map((c) => [
          c.id,
          c.monthly_limit_cents !== null && c.limit_currency
            ? toEditable(c.monthly_limit_cents, c.limit_currency)
            : '',
        ]),
      )
      limitCurrencyDrafts = Object.fromEntries(
        categories.map((c) => [c.id, c.limit_currency ?? lastCurrency()]),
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
    const cents = parseAmount(budgetAmountText, budgetCurrency)
    if (cents === null) {
      budgetError = `Enter an amount greater than 0 in ${budgetCurrency} (${amountHint(budgetCurrency)}).`
      return
    }
    try {
      await api.setBudget(month, budgetCurrency, cents)
      rememberCurrency(budgetCurrency)
      budgetAmountText = ''
      budgets = await api.listBudgets(month)
    } catch (err) {
      budgetError = describe(err, 'Could not save the budget.')
    }
  }

  async function removeBudget(budget: Budget) {
    budgetError = null
    try {
      await api.deleteBudget(month, budget.currency)
      budgets = await api.listBudgets(month)
    } catch (err) {
      budgetError = describe(err, 'Could not remove the budget.')
    }
  }

  /**
   * Parses an optional limit. Empty means no limit (null). Returns undefined when the text is
   * not a valid positive amount in the given currency.
   */
  function parseLimit(text: string, code: string): number | null | undefined {
    if (text.trim() === '') return null
    return parseAmount(text, code) ?? undefined
  }

  async function addCategory(event: SubmitEvent) {
    event.preventDefault()
    categoryError = null
    if (!newName.trim()) {
      categoryError = 'Enter a category name.'
      return
    }
    const limit = parseLimit(newLimitText, newLimitCurrency)
    if (limit === undefined) {
      categoryError = `Limit must be an amount greater than 0 in ${newLimitCurrency} (${amountHint(newLimitCurrency)}).`
      return
    }
    try {
      await api.createCategory({
        name: newName.trim(),
        monthly_limit_cents: limit,
        limit_currency: limit === null ? null : newLimitCurrency,
      })
      rememberCurrency(newLimitCurrency)
      newName = ''
      newLimitText = ''
      await loadCategories()
    } catch (err) {
      categoryError = describe(err, 'Could not add the category.')
    }
  }

  async function saveLimit(cat: Category) {
    categoryError = null
    const code = limitCurrencyDrafts[cat.id] ?? lastCurrency()
    const limit = parseLimit(limitDrafts[cat.id] ?? '', code)
    if (limit === undefined) {
      categoryError = `Limit for ${cat.name} must be an amount greater than 0 in ${code} (${amountHint(code)}).`
      return
    }
    try {
      await api.updateCategory(cat.id, {
        name: cat.name,
        monthly_limit_cents: limit,
        limit_currency: limit === null ? null : code,
      })
      rememberCurrency(code)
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
      await api.updateCategory(cat.id, {
        name,
        monthly_limit_cents: cat.monthly_limit_cents,
        limit_currency: cat.limit_currency,
      })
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

  <section class="card stack-sm">
    <h2>Total budget for this month</h2>
    <p class="muted">One budget per currency. Amounts are never converted between currencies.</p>

    {#if budgetError}
      <p class="error" role="alert">{budgetError}</p>
    {/if}

    <form class="row" onsubmit={saveBudget} novalidate>
      <label>
        Currency
        <select bind:value={budgetCurrency}>
          {#each CURRENCIES as code (code)}
            <option value={code}>{code}</option>
          {/each}
        </select>
      </label>
      <label>
        Amount
        <input type="text" inputmode="decimal" placeholder="e.g. 5000000" bind:value={budgetAmountText} style="width: 12rem" />
      </label>
      <button type="submit">Set budget</button>
    </form>

    <table class="table">
      <thead>
        <tr>
          <th>Currency</th>
          <th class="num">Budget</th>
          <th><span class="sr-only">Actions</span></th>
        </tr>
      </thead>
      <tbody>
        {#each budgets as budget (budget.currency)}
          <tr>
            <td>{budget.currency}</td>
            <td class="num">{formatMoney(budget.amount_cents, budget.currency)}</td>
            <td>
              <div class="actions">
                <button type="button" class="ghost" onclick={() => { budgetCurrency = budget.currency; budgetAmountText = toEditable(budget.amount_cents, budget.currency) }}>Edit</button>
                <button type="button" class="ghost danger" onclick={() => removeBudget(budget)}>Remove</button>
              </div>
            </td>
          </tr>
        {:else}
          <tr><td colspan="3" class="muted">No budget set for this month.</td></tr>
        {/each}
      </tbody>
    </table>
  </section>

  <section class="card stack-sm">
    <h2>Categories</h2>
    <p class="muted">A category limit applies to every month, in the currency you pick. Leave it empty for no limit.</p>

    {#if categoryError}
      <p class="error" role="alert">{categoryError}</p>
    {/if}

    <form class="row" onsubmit={addCategory} novalidate>
      <label>
        Name
        <input type="text" bind:value={newName} maxlength="50" placeholder="e.g. Coffee" />
      </label>
      <label>
        Limit currency
        <select bind:value={newLimitCurrency}>
          {#each CURRENCIES as code (code)}
            <option value={code}>{code}</option>
          {/each}
        </select>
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
                <select aria-label="Limit currency for {cat.name}" bind:value={limitCurrencyDrafts[cat.id]}>
                  {#each CURRENCIES as code (code)}
                    <option value={code}>{code}</option>
                  {/each}
                </select>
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

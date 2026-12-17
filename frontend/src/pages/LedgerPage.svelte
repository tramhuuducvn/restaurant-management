<script lang="ts">
  import { api, ApiError } from '../lib/api'
  import { CURRENCIES, formatMoney, lastCurrency, parseAmount, rememberCurrency, todayIso } from '../lib/money'
  import type { LedgerEntry, LedgerKind } from '../lib/types'

  type Status = 'open' | 'settled' | 'all'

  let entries = $state<LedgerEntry[]>([])
  let status = $state<Status>('open')
  let error = $state<string | null>(null)
  let loading = $state(false)

  // Add-entry form.
  let kind = $state<LedgerKind>('lent')
  let counterparty = $state('')
  let currency = $state(lastCurrency())
  let amountText = $state('')
  let entryDate = $state(todayIso())
  let note = $state('')
  let formError = $state<string | null>(null)
  let saving = $state(false)

  // Which entry's repayment form is open, and its draft values.
  let settlingId = $state<string | null>(null)
  let settleAmount = $state('')
  let settleDate = $state(todayIso())
  let settleError = $state<string | null>(null)

  const KIND_LABEL: Record<LedgerKind, string> = {
    lent: 'Lent to',
    held: 'Held by',
  }
  const REPAY_LABEL: Record<LedgerKind, string> = {
    lent: 'Record repayment',
    held: 'Record return',
  }

  /** Outstanding totals per currency and direction. Currencies are never added together. */
  const totals = $derived.by(() => {
    const map = new Map<string, { lent: number; held: number }>()
    for (const e of entries) {
      const row = map.get(e.currency) ?? { lent: 0, held: 0 }
      row[e.kind] += e.outstanding_cents
      map.set(e.currency, row)
    }
    return [...map.entries()].sort(([a], [b]) => a.localeCompare(b))
  })

  const knownNames = $derived([...new Set(entries.map((e) => e.counterparty))].sort())

  async function load() {
    loading = true
    error = null
    try {
      entries = await api.listLedger(status)
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Could not load entries.'
    } finally {
      loading = false
    }
  }

  // Reload when the status filter changes.
  $effect(() => {
    void status
    void load()
  })

  async function addEntry(event: SubmitEvent) {
    event.preventDefault()
    formError = null
    const cents = parseAmount(amountText, currency)
    if (!counterparty.trim()) {
      formError = 'Enter who the money is with.'
      return
    }
    if (cents === null) {
      formError = `Enter an amount greater than 0 in ${currency}.`
      return
    }
    saving = true
    try {
      await api.createLedger({
        kind,
        counterparty: counterparty.trim(),
        currency,
        amount_cents: cents,
        entry_date: entryDate,
        note: note.trim(),
      })
      rememberCurrency(currency)
      counterparty = ''
      amountText = ''
      note = ''
      entryDate = todayIso()
      await load()
    } catch (err) {
      formError = err instanceof ApiError ? err.message : 'Could not save the entry.'
    } finally {
      saving = false
    }
  }

  function openSettle(entry: LedgerEntry) {
    settlingId = entry.id
    settleAmount = ''
    settleDate = todayIso()
    settleError = null
  }

  async function settle(entry: LedgerEntry) {
    settleError = null
    const cents = parseAmount(settleAmount, entry.currency)
    if (cents === null) {
      settleError = `Enter an amount greater than 0 in ${entry.currency}.`
      return
    }
    if (cents > entry.outstanding_cents) {
      settleError = `Only ${formatMoney(entry.outstanding_cents, entry.currency)} is outstanding.`
      return
    }
    try {
      await api.addSettlement(entry.id, { amount_cents: cents, settled_on: settleDate, note: '' })
      settlingId = null
      await load()
    } catch (err) {
      settleError = err instanceof ApiError ? err.message : 'Could not record it.'
    }
  }

  async function removeSettlement(entry: LedgerEntry, settlementId: string) {
    if (!confirm('Remove this repayment record?')) return
    try {
      await api.deleteSettlement(entry.id, settlementId)
      await load()
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Could not remove the repayment.'
    }
  }

  async function removeEntry(entry: LedgerEntry) {
    if (!confirm(`Delete this entry with ${entry.counterparty}, including its repayment history?`)) return
    try {
      await api.deleteLedger(entry.id)
      await load()
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Could not delete the entry.'
    }
  }
</script>

<section class="stack">
  <div class="section-title">
    <h1>Lent &amp; held</h1>
    <label>
      Show
      <select bind:value={status}>
        <option value="open">Still outstanding</option>
        <option value="settled">Settled</option>
        <option value="all">All</option>
      </select>
    </label>
  </div>
  <p class="muted">
    Money you lent out or are holding for someone else. This is not spending, so it does not change
    your budgets or expense totals.
  </p>

  {#if totals.length > 0}
    <div class="stat-grid">
      {#each totals as [code, row] (code)}
        <div class="card">
          <div class="stat-label">{code} · owed to you</div>
          <div class="stat-value">{formatMoney(row.lent, code)}</div>
          <div class="muted">Held for you: {formatMoney(row.held, code)}</div>
        </div>
      {/each}
    </div>
  {/if}

  <form class="card row" onsubmit={addEntry} novalidate>
    <label>
      Type
      <select bind:value={kind}>
        <option value="lent">I lent money to someone</option>
        <option value="held">I gave money to someone to hold</option>
      </select>
    </label>
    <label class="grow">
      Person
      <input type="text" list="ledger-names" bind:value={counterparty} maxlength="100" placeholder="e.g. Minh" />
      <datalist id="ledger-names">
        {#each knownNames as name (name)}
          <option value={name}></option>
        {/each}
      </datalist>
    </label>
    <label>
      Currency
      <select bind:value={currency}>
        {#each CURRENCIES as code (code)}
          <option value={code}>{code}</option>
        {/each}
      </select>
    </label>
    <label>
      Amount
      <input type="text" inputmode="decimal" placeholder="0.00" bind:value={amountText} style="width: 9rem" />
    </label>
    <label>
      Date
      <input type="date" bind:value={entryDate} />
    </label>
    <label class="grow">
      Note
      <input type="text" bind:value={note} maxlength="500" placeholder="optional" />
    </label>
    <button type="submit" disabled={saving}>{saving ? 'Saving…' : 'Add'}</button>
    {#if formError}
      <p class="error grow" role="alert">{formError}</p>
    {/if}
  </form>

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  <div class="card">
    {#if loading}
      <p class="muted" role="status">Loading…</p>
    {:else if entries.length === 0}
      <p class="muted">Nothing here yet.</p>
    {:else}
      <table class="table">
        <thead>
          <tr>
            <th>Date</th>
            <th>With</th>
            <th class="num">Original</th>
            <th class="num">Settled</th>
            <th class="num">Outstanding</th>
            <th><span class="sr-only">Actions</span></th>
          </tr>
        </thead>
        <tbody>
          {#each entries as entry (entry.id)}
            <tr>
              <td>{entry.entry_date}</td>
              <td>
                <strong>{entry.counterparty}</strong>
                <span class="badge">{KIND_LABEL[entry.kind]}</span>
                {#if entry.note}<div class="muted">{entry.note}</div>{/if}
              </td>
              <td class="num">{formatMoney(entry.amount_cents, entry.currency)}</td>
              <td class="num">{formatMoney(entry.settled_cents, entry.currency)}</td>
              <td class="num">
                {#if entry.outstanding_cents === 0}
                  <span class="muted">settled</span>
                {:else}
                  {formatMoney(entry.outstanding_cents, entry.currency)}
                {/if}
              </td>
              <td>
                <div class="actions">
                  {#if entry.outstanding_cents > 0}
                    <button type="button" class="ghost" onclick={() => openSettle(entry)}>{REPAY_LABEL[entry.kind]}</button>
                  {/if}
                  <button type="button" class="ghost danger" onclick={() => removeEntry(entry)}>Delete</button>
                </div>
              </td>
            </tr>
            {#if settlingId === entry.id}
              <tr>
                <td colspan="6">
                  <form class="row" onsubmit={(e) => { e.preventDefault(); void settle(entry) }} novalidate>
                    <label>
                      Amount ({entry.currency})
                      <input type="text" inputmode="decimal" bind:value={settleAmount} style="width: 9rem" />
                    </label>
                    <label>
                      Date
                      <input type="date" bind:value={settleDate} />
                    </label>
                    <button type="submit">Save</button>
                    <button type="button" class="ghost" onclick={() => (settlingId = null)}>Cancel</button>
                    {#if settleError}
                      <p class="error grow" role="alert">{settleError}</p>
                    {/if}
                  </form>
                </td>
              </tr>
            {/if}
            {#each entry.settlements as s (s.id)}
              <tr>
                <td class="muted">{s.settled_on}</td>
                <td class="muted" colspan="2">↳ {entry.kind === 'lent' ? 'repaid' : 'returned'}</td>
                <td class="num muted">{formatMoney(s.amount_cents, entry.currency)}</td>
                <td></td>
                <td>
                  <div class="actions">
                    <button type="button" class="ghost danger" onclick={() => removeSettlement(entry, s.id)}>Remove</button>
                  </div>
                </td>
              </tr>
            {/each}
          {/each}
        </tbody>
      </table>
    {/if}
  </div>
</section>

<script lang="ts">
    import { api, ApiError } from "../lib/api";
    import {
        CURRENCIES,
        currentMonth,
        formatMoney,
        lastCurrency,
        monthRange,
        parseAmount,
        rememberCurrency,
        todayIso,
        toEditable,
    } from "../lib/money";
    import type {
        Category,
        Expense,
        ExpenseFilter,
        ExpenseInput,
    } from "../lib/types";

    const PAGE_SIZE = 50;

    // Form state. `editingId` is set while an existing expense is being edited.
    let editingId = $state<string | null>(null);
    let amountText = $state("");
    let currency = $state(lastCurrency());
    let spentOn = $state(todayIso());
    let categoryId = $state("");
    let merchant = $state("");
    let note = $state("");
    let formError = $state<string | null>(null);
    let saving = $state(false);

    // Filter state.
    let filterMonth = $state(currentMonth());
    let filterCategory = $state("");
    let filterCurrency = $state("");
    let search = $state("");

    let categories = $state<Category[]>([]);
    let expenses = $state<Expense[]>([]);
    let hasMore = $state(false);
    let listError = $state<string | null>(null);

    /** Totals of the loaded rows, one per currency. Currencies are never added together. */
    const shownTotals = $derived.by(() => {
        const totals = new Map<string, number>();
        for (const e of expenses)
            totals.set(
                e.currency,
                (totals.get(e.currency) ?? 0) + e.amount_cents,
            );
        return [...totals.entries()].sort(([a], [b]) => a.localeCompare(b));
    });

    /** Filters without paging; used for both the list and the CSV export. */
    function baseFilter(): ExpenseFilter {
        const range = monthRange(filterMonth);
        return {
            from: range.from,
            to: range.to,
            category_id: filterCategory || undefined,
            currency: filterCurrency || undefined,
            q: search.trim() || undefined,
        };
    }

    function currentFilter(offset: number): ExpenseFilter {
        return { ...baseFilter(), limit: PAGE_SIZE, offset };
    }

    async function loadCategories() {
        try {
            categories = await api.listCategories();
        } catch {
            listError = "Could not load categories.";
        }
    }

    // Reload the first page whenever a filter changes.
    $effect(() => {
        const filter = currentFilter(0);
        let cancelled = false;
        listError = null;
        api.listExpenses(filter)
            .then((rows) => {
                if (cancelled) return;
                expenses = rows;
                hasMore = rows.length === PAGE_SIZE;
            })
            .catch((err: unknown) => {
                if (!cancelled)
                    listError =
                        err instanceof ApiError
                            ? err.message
                            : "Could not load expenses.";
            });
        return () => {
            cancelled = true;
        };
    });

    $effect(() => {
        void loadCategories();
    });

    async function loadMore() {
        try {
            const rows = await api.listExpenses(currentFilter(expenses.length));
            expenses = [...expenses, ...rows];
            hasMore = rows.length === PAGE_SIZE;
        } catch (err) {
            listError =
                err instanceof ApiError
                    ? err.message
                    : "Could not load more expenses.";
        }
    }

    async function refresh() {
        expenses = await api.listExpenses(currentFilter(0));
        hasMore = expenses.length === PAGE_SIZE;
    }

    function resetForm() {
        editingId = null;
        amountText = "";
        spentOn = todayIso();
        categoryId = "";
        merchant = "";
        note = "";
        formError = null;
    }

    function startEdit(expense: Expense) {
        editingId = expense.id;
        currency = expense.currency;
        amountText = toEditable(expense.amount_cents, expense.currency);
        spentOn = expense.spent_on;
        categoryId = expense.category_id ?? "";
        merchant = expense.merchant;
        note = expense.note;
        formError = null;
        window.scrollTo({ top: 0, behavior: "smooth" });
    }

    async function save(event: SubmitEvent) {
        event.preventDefault();
        formError = null;
        const cents = parseAmount(amountText, currency);
        if (cents === null) {
            formError = `Enter an amount greater than 0 in ${currency} (${["JPY", "KRW", "VND"].includes(currency) ? "whole numbers" : "at most two decimals"}).`;
            return;
        }
        if (!spentOn) {
            formError = "Choose a date.";
            return;
        }
        const input: ExpenseInput = {
            amount_cents: cents,
            currency,
            spent_on: spentOn,
            category_id: categoryId || null,
            merchant: merchant.trim(),
            note: note.trim(),
        };
        saving = true;
        try {
            if (editingId) {
                await api.updateExpense(editingId, input);
            } else {
                await api.createExpense(input);
            }
            rememberCurrency(currency);
            resetForm();
            await refresh();
        } catch (err) {
            formError =
                err instanceof ApiError
                    ? err.message
                    : "Could not save the expense.";
        } finally {
            saving = false;
        }
    }

    async function remove(expense: Expense) {
        if (
            !confirm(
                `Delete ${formatMoney(expense.amount_cents, expense.currency)} at ${expense.merchant || "unknown"}?`,
            )
        )
            return;
        try {
            await api.deleteExpense(expense.id);
            if (editingId === expense.id) resetForm();
            await refresh();
        } catch (err) {
            listError =
                err instanceof ApiError
                    ? err.message
                    : "Could not delete the expense.";
        }
    }

    async function exportCsv() {
        try {
            await api.downloadExpensesCsv(baseFilter());
        } catch (err) {
            listError =
                err instanceof ApiError ? err.message : "Export failed.";
        }
    }
</script>

<section class="stack">
    <h1>{editingId ? "Edit expense" : "Add expense"}</h1>

    <form class="card row" onsubmit={save} novalidate>
        <label class="grow">
            Merchant
            <input
                type="text"
                bind:value={merchant}
                maxlength="100"
                placeholder="Where you spent it"
            />
        </label>
        <label>
            Amount
            <input
                type="text"
                inputmode="decimal"
                placeholder="0.00"
                bind:value={amountText}
                required
                autocomplete="off"
                style="width: 9rem"
            />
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
            Category
            <select bind:value={categoryId}>
                <option value="">Uncategorized</option>
                {#each categories as cat (cat.id)}
                    <option value={cat.id}>{cat.name}</option>
                {/each}
            </select>
        </label>
        <label>
            Date
            <input type="date" bind:value={spentOn} required />
        </label>
        <label class="grow">
            Note
            <input type="text" bind:value={note} maxlength="500" />
        </label>
        <div class="row">
            <button type="submit" disabled={saving}>
                {saving ? "Saving…" : editingId ? "Save changes" : "Add"}
            </button>
            {#if editingId}
                <button type="button" class="ghost" onclick={resetForm}>
                    Cancel
                </button>
            {/if}
        </div>
        {#if formError}
            <p class="error grow" role="alert">{formError}</p>
        {/if}
    </form>

    <div class="section-title">
        <h2>Expenses</h2>
        <div class="row">
            <label>
                Month
                <input type="month" bind:value={filterMonth} />
            </label>
            <label>
                Currency
                <select bind:value={filterCurrency}>
                    <option value="">All currencies</option>
                    {#each CURRENCIES as code (code)}
                        <option value={code}>{code}</option>
                    {/each}
                </select>
            </label>
            <label>
                Category
                <select bind:value={filterCategory}>
                    <option value="">All categories</option>
                    {#each categories as cat (cat.id)}
                        <option value={cat.id}>{cat.name}</option>
                    {/each}
                </select>
            </label>
            <label>
                Search
                <input
                    type="search"
                    bind:value={search}
                    placeholder="Merchant or note"
                    maxlength="100"
                />
            </label>
            <button type="button" class="ghost" onclick={exportCsv}>
                Export CSV
            </button>
        </div>
    </div>

    {#if listError}
        <p class="error" role="alert">{listError}</p>
    {/if}

    <div class="card">
        {#if expenses.length === 0}
            <p class="muted">No expenses match these filters.</p>
        {:else}
            <table class="table">
                <thead>
                    <tr>
                        <th>Date</th>
                        <th>Merchant</th>
                        <th>Category</th>
                        <th>Note</th>
                        <th class="num">Amount</th>
                        <th><span class="sr-only">Actions</span></th>
                    </tr>
                </thead>
                <tbody>
                    {#each expenses as expense (expense.id)}
                        <tr>
                            <td>{expense.spent_on}</td>
                            <td>{expense.merchant || "—"}</td>
                            <td>{expense.category_name ?? "Uncategorized"}</td>
                            <td class="muted">{expense.note}</td>
                            <td class="num">
                                {formatMoney(
                                    expense.amount_cents,
                                    expense.currency,
                                )}
                            </td>
                            <td>
                                <div class="actions">
                                    <button
                                        type="button"
                                        class="ghost"
                                        onclick={() => startEdit(expense)}
                                    >
                                        Edit
                                    </button>
                                    <button
                                        type="button"
                                        class="ghost danger"
                                        onclick={() => remove(expense)}
                                    >
                                        Delete
                                    </button>
                                </div>
                            </td>
                        </tr>
                    {/each}
                </tbody>
                <tfoot>
                    <tr>
                        <th colspan="4">Shown, per currency</th>
                        <th class="num">
                            {#each shownTotals as [code, total] (code)}
                                <div>{formatMoney(total, code)}</div>
                            {/each}
                        </th>
                        <th></th>
                    </tr>
                </tfoot>
            </table>
            {#if hasMore}
                <div class="center">
                    <button type="button" class="ghost" onclick={loadMore}>
                        Load more
                    </button>
                </div>
            {/if}
        {/if}
    </div>
</section>

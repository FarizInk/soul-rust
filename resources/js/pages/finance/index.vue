<script setup lang="ts">
import { Head, Link, router, usePage } from '@inertiajs/vue3';
import { ArrowDownRight, ArrowUpRight, ChevronLeft, ChevronRight, Plus, ReceiptText, SearchX } from '@lucide/vue';
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import Button from '@/components/ds/Button.vue';
import EmptyState from '@/components/ds/EmptyState.vue';
import FilterTabs from '@/components/ds/FilterTabs.vue';
import PageHeader from '@/components/ds/PageHeader.vue';
import SearchField from '@/components/ds/SearchField.vue';
import TransactionModal from '@/components/finance/TransactionModal.vue';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import { formatIDR, groupByDay, monthRange, shiftMonth } from '@/lib/money';
import { pageUrl } from '@/lib/pageUrl';
import { ignoreShortcut } from '@/lib/shortcuts';
import { resolveTagColor } from '@/lib/tagColor';
import financeRoute from '@/routes/finance';
import type { Transaction } from '@/types/finance';
import type { NoteTag } from '@/types/notes';

const props = defineProps<{
    transactions: Transaction[];
    pagination: { page: number; limit: number; total: number; totalPages: number };
    summary: { total_income: number; total_expense: number; balance: number };
    period: { income: number; expense: number; count: number };
    filters: { type?: string; search?: string; tag?: string; from?: string; to?: string; all?: string };
    allTags: NoteTag[];
    editing: Transaction | null;
}>();
const page = usePage();

// ---- Period ----
const month = computed(() => {
    const f = props.filters;
    if (!f.from || !f.to) return null;
    const m = f.from.slice(0, 7);
    const r = monthRange(m);
    return r.from === f.from && r.to === f.to ? m : null;
});
const periodLabel = computed(() => {
    if (month.value) {
        const [y, m] = month.value.split('-').map(Number);
        return new Date(y, m - 1, 1).toLocaleDateString('en-GB', { month: 'long', year: 'numeric' });
    }
    return props.filters.from ? `${props.filters.from} – ${props.filters.to ?? 'now'}` : 'All time';
});
const thisMonth = () => new Date().toLocaleDateString('en-CA').slice(0, 7);

const loading = ref(false);
function load(params: Record<string, string | undefined>) {
    const clean: Record<string, string> = {};
    for (const [k, v] of Object.entries({ type: props.filters.type, search: search.value || undefined, ...params }))
        if (v) clean[k] = v;
    router.get(financeRoute.index().url, clean, {
        only: ['transactions', 'pagination', 'period', 'filters'],
        preserveState: true,
        preserveScroll: true,
        replace: true,
        viewTransition: true,
        onStart: () => (loading.value = true),
        onFinish: () => (loading.value = false),
    });
}
const periodParams = () =>
    month.value
        ? monthRange(month.value)
        : props.filters.all
          ? { all: '1' }
          : { from: props.filters.from, to: props.filters.to };
const goMonth = (m: string) => load({ ...monthRange(m) });
const goAllTime = () => load({ all: '1' });

// ---- Filters ----
type Kind = 'all' | 'income' | 'expense';
const kind = computed<Kind>({
    get: () => (props.filters.type === 'income' || props.filters.type === 'expense' ? props.filters.type : 'all'),
    set: (v) => load({ ...periodParams(), type: v === 'all' ? undefined : v }),
});
const search = ref(props.filters.search ?? '');
let timer: ReturnType<typeof setTimeout> | null = null;
watch(search, () => {
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => load({ ...periodParams() }), 300);
});

// ---- Ledger ----
const days = computed(() => groupByDay(props.transactions));
const net = computed(() => props.period.income - props.period.expense);
const flowTotal = computed(() => props.period.income + props.period.expense);
const share = (n: number) => (flowTotal.value ? Math.max(2, (n / flowTotal.value) * 100) : 0);
const dayLabel = (d: string) => {
    const date = new Date(`${d}T00:00:00`);
    const today = new Date().toLocaleDateString('en-CA');
    if (d === today) return 'Today';
    return date.toLocaleDateString('en-GB', { weekday: 'short', day: 'numeric', month: 'short' });
};
const pageHref = (p: number) => pageUrl(page.url, p);

// ---- Modal ----
const modalOpen = ref(false);
const selected = ref<Transaction | null>(null);
const openNew = () => {
    selected.value = null;
    modalOpen.value = true;
};
const openEdit = (t: Transaction) => {
    selected.value = t;
    modalOpen.value = true;
};
/** Deep links (?new=1, ?edit=id) open the modal once, then leave the URL clean. */
function stripModalQuery() {
    const q = new URLSearchParams(window.location.search);
    if (!q.has('new') && !q.has('edit')) return;
    q.delete('new');
    q.delete('edit');
    window.history.replaceState(window.history.state, '', window.location.pathname + (q.size ? `?${q}` : ''));
}

const onKey = (e: KeyboardEvent) => {
    if (e.key !== 'n' || ignoreShortcut(e)) return;
    e.preventDefault();
    openNew();
};
onMounted(() => {
    const q = new URLSearchParams(window.location.search);
    if (props.editing) openEdit(props.editing);
    else if (q.has('new')) openNew();
    stripModalQuery();
    window.addEventListener('keydown', onKey);
});
onUnmounted(() => window.removeEventListener('keydown', onKey));
</script>

<template>
    <Head title="Finance" />

    <FluidAppLayout>
        <PageHeader title="Finance">
            <template #actions>
                <Button variant="primary" :icon="Plus" @click="openNew">Add transaction</Button>
            </template>
        </PageHeader>

        <!-- Hero: balance + the selected period's flow -->
        <section class="mt-8 grid gap-3 lg:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)]">
            <div
                class="bg-tile-void text-ink-on-dark flex min-h-[220px] flex-col justify-between rounded-lg p-6 sm:p-8"
            >
                <p class="text-ink-on-dark-muted text-[13px]">Balance, all time</p>
                <p
                    class="mt-6 break-all font-mono text-[44px] font-medium leading-none tracking-tight tabular-nums sm:text-[56px]"
                    :class="summary.balance < 0 ? 'text-negative' : ''"
                >
                    {{ formatIDR(summary.balance) }}
                </p>
                <div
                    class="text-ink-on-dark-muted mt-6 flex flex-wrap gap-x-6 gap-y-1 font-mono text-[12px] tabular-nums"
                >
                    <span>In {{ formatIDR(summary.total_income) }}</span>
                    <span>Out {{ formatIDR(summary.total_expense) }}</span>
                </div>
            </div>

            <div class="bg-card flex flex-col gap-5 rounded-lg p-6 sm:p-8">
                <div class="flex items-center gap-1">
                    <button
                        type="button"
                        class="text-ink-muted hover:bg-control hover:text-ink inline-flex size-9 items-center justify-center rounded-pill"
                        aria-label="Previous month"
                        @click="goMonth(shiftMonth(month ?? thisMonth(), -1))"
                    >
                        <ChevronLeft :size="18" />
                    </button>
                    <p class="min-w-0 flex-1 text-center text-[15px] font-medium" aria-live="polite">
                        {{ periodLabel }}
                    </p>
                    <button
                        type="button"
                        class="text-ink-muted hover:bg-control hover:text-ink inline-flex size-9 items-center justify-center rounded-pill disabled:opacity-30"
                        aria-label="Next month"
                        :disabled="!!month && month >= thisMonth()"
                        @click="goMonth(shiftMonth(month ?? thisMonth(), 1))"
                    >
                        <ChevronRight :size="18" />
                    </button>
                </div>

                <dl class="grid grid-cols-2 gap-4">
                    <div>
                        <dt class="text-ink-muted inline-flex items-center gap-1.5 text-[13px]">
                            <ArrowUpRight :size="15" class="text-live" aria-hidden="true" /> Money in
                        </dt>
                        <dd class="text-live mt-1 font-mono text-[22px] tabular-nums">
                            {{ formatIDR(period.income) }}
                        </dd>
                    </div>
                    <div>
                        <dt class="text-ink-muted inline-flex items-center gap-1.5 text-[13px]">
                            <ArrowDownRight :size="15" class="text-negative" aria-hidden="true" /> Money out
                        </dt>
                        <dd class="text-negative mt-1 font-mono text-[22px] tabular-nums">
                            {{ formatIDR(period.expense) }}
                        </dd>
                    </div>
                </dl>

                <!-- Flow bar: how the period splits between in and out -->
                <div
                    class="bg-sunken flex h-3 gap-1 overflow-hidden rounded-pill p-0.5"
                    role="img"
                    :aria-label="`Money in ${formatIDR(period.income)}, money out ${formatIDR(period.expense)}`"
                >
                    <span
                        v-if="period.income"
                        class="bg-live rounded-pill transition-[width] duration-slow ease-soft"
                        :style="{ width: `${share(period.income)}%` }"
                    />
                    <span
                        v-if="period.expense"
                        class="bg-negative rounded-pill transition-[width] duration-slow ease-soft"
                        :style="{ width: `${share(period.expense)}%` }"
                    />
                </div>

                <div class="mt-auto flex items-center justify-between gap-3">
                    <p class="text-sm">
                        Net
                        <span class="font-mono tabular-nums" :class="net < 0 ? 'text-negative' : 'text-live'">{{
                            formatIDR(net, { sign: net < 0 ? '−' : '+' })
                        }}</span>
                        <span class="text-ink-muted">
                            · {{ period.count }} {{ period.count === 1 ? 'transaction' : 'transactions' }}</span
                        >
                    </p>
                    <button
                        v-if="!filters.all"
                        type="button"
                        class="text-ink-muted hover:text-ink text-[13px]"
                        @click="goAllTime"
                    >
                        All time
                    </button>
                    <button
                        v-else
                        type="button"
                        class="text-ink-muted hover:text-ink text-[13px]"
                        @click="goMonth(thisMonth())"
                    >
                        This month
                    </button>
                </div>
            </div>
        </section>

        <!-- Toolbar -->
        <div class="mt-8 flex flex-col gap-3 sm:flex-row sm:items-center">
            <SearchField
                v-model="search"
                label="Search transactions"
                placeholder="Search by description"
                :pending="loading"
                class="sm:max-w-sm sm:flex-1"
            />
            <FilterTabs
                v-model="kind"
                label="Show"
                :options="[
                    { value: 'all', label: 'All' },
                    { value: 'income', label: 'Money in' },
                    { value: 'expense', label: 'Money out' },
                ]"
                class="sm:ml-auto"
            />
        </div>

        <!-- Ledger -->
        <div v-if="days.length" class="mt-6 flex flex-col gap-6" :class="{ 'opacity-60 transition-opacity': loading }">
            <section v-for="day in days" :key="day.date" :aria-label="dayLabel(day.date)">
                <header class="mb-2 flex items-baseline justify-between px-2">
                    <h2 class="text-[13px] font-medium">{{ dayLabel(day.date) }}</h2>
                    <p class="text-ink-muted font-mono text-[12px] tabular-nums">
                        {{ formatIDR(day.net, { sign: day.net < 0 ? '−' : '+' }) }}
                    </p>
                </header>
                <ul class="bg-card flex flex-col rounded-lg p-1.5">
                    <li
                        v-for="t in day.items"
                        :key="t.id"
                        :style="{ 'view-transition-name': `tx-${t.id}`, 'view-transition-class': 'note-card' }"
                    >
                        <button
                            type="button"
                            class="hover:bg-control flex w-full items-center gap-4 rounded-md p-3 text-left transition-colors duration-fast"
                            @click="openEdit(t)"
                        >
                            <span
                                class="inline-flex size-11 shrink-0 items-center justify-center rounded-md"
                                :class="
                                    t.type === 'income'
                                        ? 'bg-tile-lilac text-ink-on-bright'
                                        : 'bg-tile-deep text-ink-on-dark'
                                "
                                aria-hidden="true"
                            >
                                <ArrowUpRight v-if="t.type === 'income'" :size="18" />
                                <ArrowDownRight v-else :size="18" />
                            </span>
                            <span class="min-w-0 flex-1">
                                <span class="block truncate text-[15px]">{{
                                    t.description || (t.type === 'income' ? 'Money in' : 'Money out')
                                }}</span>
                                <span v-if="t.tags.length" class="text-ink-muted mt-0.5 flex gap-3 text-[12px]">
                                    <span
                                        v-for="tag in t.tags.slice(0, 3)"
                                        :key="tag.id"
                                        class="inline-flex items-center gap-1.5"
                                    >
                                        <span
                                            class="size-1.5 rounded-pill"
                                            :style="{ background: resolveTagColor(tag.color) }"
                                        />{{ tag.name }}
                                    </span>
                                </span>
                            </span>
                            <span
                                class="shrink-0 font-mono text-[15px] tabular-nums"
                                :class="t.type === 'income' ? 'text-live' : 'text-negative'"
                            >
                                {{ formatIDR(t.amount, { sign: t.type === 'income' ? '+' : '−' }) }}
                            </span>
                            <span class="sr-only">Edit</span>
                        </button>
                    </li>
                </ul>
            </section>

            <nav v-if="pagination.totalPages > 1" class="flex items-center justify-center gap-4" aria-label="Pages">
                <Link
                    v-if="pagination.page > 1"
                    :href="pageHref(pagination.page - 1)"
                    preserve-scroll
                    class="bg-control hover:bg-control-hover inline-flex size-10 items-center justify-center rounded-pill"
                    aria-label="Newer"
                    ><ChevronLeft :size="18"
                /></Link>
                <span class="text-ink-muted font-mono text-[12px] tabular-nums"
                    >{{ pagination.page }} / {{ pagination.totalPages }}</span
                >
                <Link
                    v-if="pagination.page < pagination.totalPages"
                    :href="pageHref(pagination.page + 1)"
                    preserve-scroll
                    class="bg-control hover:bg-control-hover inline-flex size-10 items-center justify-center rounded-pill"
                    aria-label="Older"
                    ><ChevronRight :size="18"
                /></Link>
            </nav>
        </div>

        <EmptyState
            v-else-if="filters.search || filters.type"
            :icon="SearchX"
            title="Nothing matches"
            body="Try another word, or show every transaction type."
            class="mt-6"
        />
        <EmptyState
            v-else
            :icon="ReceiptText"
            :title="`No transactions in ${periodLabel}`"
            body="Add money in or out, or look at another month."
            class="mt-6"
        >
            <Button variant="primary" size="sm" :icon="Plus" @click="openNew">Add transaction</Button>
        </EmptyState>

        <TransactionModal v-model:open="modalOpen" :transaction="selected" :all-tags="allTags" />
    </FluidAppLayout>
</template>

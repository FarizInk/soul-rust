<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import {
    ArrowDownRight,
    ArrowRight,
    ArrowUpRight,
    BookOpen,
    Code2,
    Eye,
    EyeOff,
    FileText,
    HardDrive,
    Key,
    Pin,
    Plus,
    Settings,
    Wallet,
} from '@lucide/vue';
import { computed, onMounted, ref } from 'vue';
import Button from '@/components/ds/Button.vue';
import IconButton from '@/components/ds/IconButton.vue';
import NoteComposer from '@/components/notes/NoteComposer.vue';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import { formatIDR } from '@/lib/money';
import { excerpt } from '@/lib/noteText';
import { resolveTagColor } from '@/lib/tagColor';
import apiKeysRoute from '@/routes/api-keys';
import financeRoute from '@/routes/finance';
import notesRoute from '@/routes/notes';
import tempUploadRoute from '@/routes/temp-upload';
import type { NoteTag } from '@/types/notes';

const props = defineProps<{
    finance: { total_income: number; total_expense: number; balance: number };
    notesData: { chart: number[]; public: number; favorite: number; deleted: number; total: number };
    thisMonth: {
        transactions: number;
        income: number;
        expense: number;
        income_change: number | null;
        expense_change: number | null;
    };
    storage: { files: number; bytes: number };
    apiKeys: { active: number; revoked: number };
    recentNotes: Array<{
        id: string;
        name: string;
        description: string | null;
        is_pinned: boolean;
        updated_at: string;
        tags: NoteTag[];
    }>;
    recentTransactions: Array<{
        id: string;
        type: 'income' | 'expense';
        amount: number;
        description: string | null;
        transaction_date: string;
    }>;
}>();

const page = usePage();
const user = computed(() => page.props.auth?.user as { name?: string; is_admin?: boolean } | undefined);
const firstName = computed(() => (user.value?.name ?? '').split(' ')[0]);
const greeting = computed(() => {
    const h = new Date().getHours();
    return h < 11 ? 'Good morning' : h < 15 ? 'Good afternoon' : h < 19 ? 'Good evening' : 'Good night';
});
const today = new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' });

// Amounts can be hidden on shared screens; the choice is remembered.
const showAmounts = ref(true);
onMounted(() => (showAmounts.value = localStorage.getItem('dashboardShowAmounts') !== 'false'));
const toggleAmounts = () => {
    showAmounts.value = !showAmounts.value;
    localStorage.setItem('dashboardShowAmounts', String(showAmounts.value));
};
const money = (n: number, sign?: '+' | '−') => (showAmounts.value ? formatIDR(n, { sign }) : 'Rp ••••');

const monthNet = computed(() => props.thisMonth.income - props.thisMonth.expense);
const monthFlow = computed(() => props.thisMonth.income + props.thisMonth.expense);
const share = (n: number) => (monthFlow.value ? Math.max(2, (n / monthFlow.value) * 100) : 0);

// 7-day notes activity (oldest → today)
const days = computed(() =>
    props.notesData.chart.map((count, i) => {
        const d = new Date();
        d.setDate(d.getDate() - (props.notesData.chart.length - 1 - i));
        return {
            count,
            label: d.toLocaleDateString('en-GB', { weekday: 'narrow' }),
            today: i === props.notesData.chart.length - 1,
        };
    }),
);
const chartMax = computed(() => Math.max(1, ...props.notesData.chart));
const weekTotal = computed(() => props.notesData.chart.reduce((a, b) => a + b, 0));

const bytes = (b: number) =>
    b < 1048576
        ? `${(b / 1024).toFixed(0)} KB`
        : b < 1073741824
          ? `${(b / 1048576).toFixed(1)} MB`
          : `${(b / 1073741824).toFixed(2)} GB`;
const ago = (d: string) => {
    const mins = Math.round((Date.now() - new Date(d).getTime()) / 60000);
    if (mins < 60) return `${Math.max(1, mins)}m`;
    if (mins < 1440) return `${Math.round(mins / 60)}h`;
    return new Date(d).toLocaleDateString('en-GB', { day: 'numeric', month: 'short' });
};

const adminLinks = [
    { title: 'Admin panel', href: '/filament', icon: Settings },
    { title: 'API docs', href: '/docs', icon: FileText },
    { title: 'API reference', href: '/scalar', icon: Code2 },
];
</script>

<template>
    <Head title="Dashboard" />

    <FluidAppLayout>
        <div class="grid grid-cols-1 gap-3 md:grid-cols-4 md:gap-4">
            <!-- Greeting + capture -->
            <section
                class="bg-accent text-ink-on-accent flex flex-col justify-between gap-8 rounded-lg p-6 sm:p-8 md:col-span-4 lg:col-span-3 lg:row-span-1"
            >
                <div>
                    <p class="font-mono text-[12px] opacity-80">{{ today }}</p>
                    <h1
                        class="mt-3 text-balance text-[40px] font-bold leading-[1.05] tracking-[-0.03em] sm:text-display-xl"
                    >
                        {{ greeting }}{{ firstName ? `, ${firstName}` : '' }}.
                    </h1>
                </div>
                <div class="flex flex-col gap-3 sm:flex-row sm:items-center">
                    <NoteComposer class="min-w-0 flex-1 !shadow-none" />
                    <Button
                        :href="financeRoute.index({ query: { new: 1 } }).url"
                        :icon="Wallet"
                        class="!bg-tile-void !text-ink-on-dark hover:!opacity-90"
                        >Add transaction</Button
                    >
                </div>
            </section>

            <!-- Week activity -->
            <section
                class="bg-card flex flex-col rounded-lg p-6 md:col-span-2 lg:col-span-1"
                aria-label="Notes this week"
            >
                <div class="flex items-baseline justify-between">
                    <h2 class="section-title">This week</h2>
                    <p class="text-ink-muted font-mono text-[12px]">{{ weekTotal }} notes</p>
                </div>
                <div
                    class="mt-6 flex flex-1 items-end gap-2"
                    role="img"
                    :aria-label="`Notes per day: ${notesData.chart.join(', ')}`"
                >
                    <div
                        v-for="(d, i) in days"
                        :key="i"
                        class="flex h-full min-h-28 flex-1 flex-col items-center justify-end gap-2"
                    >
                        <span class="text-ink-muted font-mono text-[11px] tabular-nums">{{ d.count || '' }}</span>
                        <span
                            class="w-full rounded-sm transition-[height] duration-slow ease-soft"
                            :class="d.today ? 'bg-accent' : d.count ? 'bg-tile-violet' : 'bg-sunken'"
                            :style="{ height: `${Math.max(6, (d.count / chartMax) * 100)}%` }"
                        />
                        <span class="font-mono text-[11px]" :class="d.today ? 'text-ink' : 'text-ink-muted'">{{
                            d.label
                        }}</span>
                    </div>
                </div>
            </section>

            <!-- Recent notes -->
            <section class="bg-card rounded-lg p-2 md:col-span-2" aria-label="Recent notes">
                <div class="flex items-center justify-between px-4 pb-2 pt-4">
                    <h2 class="section-title">Recent notes</h2>
                    <Link
                        :href="notesRoute.index().url"
                        class="text-ink-muted hover:text-ink inline-flex items-center gap-1 text-[13px]"
                        >Notebook <ArrowRight :size="14" class="fz-nudge"
                    /></Link>
                </div>
                <ul v-if="recentNotes.length">
                    <li v-for="n in recentNotes" :key="n.id">
                        <Link
                            :href="notesRoute.show(n.id).url"
                            class="hover:bg-control flex flex-col gap-1 rounded-md px-4 py-3 transition-colors"
                        >
                            <span class="flex items-baseline gap-3">
                                <Pin
                                    v-if="n.is_pinned"
                                    :size="13"
                                    class="text-accent-text shrink-0 self-center"
                                    aria-label="Pinned"
                                />
                                <span class="min-w-0 flex-1 truncate text-[15px] font-medium">{{ n.name }}</span>
                                <span class="text-ink-muted shrink-0 font-mono text-[11px]">{{
                                    ago(n.updated_at)
                                }}</span>
                            </span>
                            <span v-if="excerpt(n.description, 90)" class="text-ink-muted truncate text-[13px]">{{
                                excerpt(n.description, 90)
                            }}</span>
                            <span v-if="n.tags.length" class="text-ink-muted flex gap-3 text-[12px]">
                                <span
                                    v-for="t in n.tags.slice(0, 3)"
                                    :key="t.id"
                                    class="inline-flex items-center gap-1.5"
                                    ><span
                                        class="size-1.5 rounded-pill"
                                        :style="{ background: resolveTagColor(t.color) }"
                                    />{{ t.name }}</span
                                >
                            </span>
                        </Link>
                    </li>
                </ul>
                <p v-else class="text-ink-muted px-4 pb-6 text-sm">No notes yet. Write one above.</p>
            </section>

            <!-- Money this month -->
            <section
                class="bg-tile-void text-ink-on-dark flex flex-col gap-5 rounded-lg p-6 md:col-span-2"
                aria-label="Money this month"
            >
                <div class="flex items-center justify-between">
                    <h2 class="section-title">This month</h2>
                    <div class="flex items-center gap-1">
                        <IconButton
                            :icon="showAmounts ? EyeOff : Eye"
                            :label="showAmounts ? 'Hide amounts' : 'Show amounts'"
                            size="sm"
                            class="!text-ink-on-dark-muted hover:!bg-tile-deep"
                            @click="toggleAmounts"
                        />
                        <Link
                            :href="financeRoute.index().url"
                            class="text-ink-on-dark-muted hover:text-ink-on-dark inline-flex items-center gap-1 text-[13px]"
                            >Ledger <ArrowRight :size="14" class="fz-nudge"
                        /></Link>
                    </div>
                </div>
                <p class="font-mono text-[36px] leading-none tabular-nums" :class="monthNet < 0 ? 'text-negative' : ''">
                    {{ money(monthNet, monthNet < 0 ? '−' : '+') }}
                </p>
                <div
                    class="flex h-3 gap-1 overflow-hidden rounded-pill bg-[color-mix(in_oklab,var(--ink-on-dark)_10%,transparent)] p-0.5"
                    aria-hidden="true"
                >
                    <span
                        v-if="thisMonth.income"
                        class="bg-live rounded-pill"
                        :style="{ width: `${share(thisMonth.income)}%` }"
                    />
                    <span
                        v-if="thisMonth.expense"
                        class="bg-negative rounded-pill"
                        :style="{ width: `${share(thisMonth.expense)}%` }"
                    />
                </div>
                <dl class="grid grid-cols-2 gap-3 text-[13px]">
                    <div>
                        <dt class="text-ink-on-dark-muted inline-flex items-center gap-1">
                            <ArrowUpRight :size="14" class="text-live" /> In
                        </dt>
                        <dd class="mt-1 font-mono text-[17px] tabular-nums">{{ money(thisMonth.income) }}</dd>
                    </div>
                    <div>
                        <dt class="text-ink-on-dark-muted inline-flex items-center gap-1">
                            <ArrowDownRight :size="14" class="text-negative" /> Out
                        </dt>
                        <dd class="mt-1 font-mono text-[17px] tabular-nums">{{ money(thisMonth.expense) }}</dd>
                    </div>
                </dl>
                <ul v-if="recentTransactions.length" class="-mx-2 mt-auto flex flex-col">
                    <li v-for="t in recentTransactions" :key="t.id">
                        <Link
                            :href="financeRoute.index({ query: { edit: t.id } }).url"
                            class="hover:bg-tile-deep flex items-center gap-3 rounded-sm px-2 py-2 text-[13px] transition-colors"
                        >
                            <ArrowUpRight v-if="t.type === 'income'" :size="14" class="text-live shrink-0" />
                            <ArrowDownRight v-else :size="14" class="text-negative shrink-0" />
                            <span class="min-w-0 flex-1 truncate">{{
                                t.description || (t.type === 'income' ? 'Money in' : 'Money out')
                            }}</span>
                            <span class="font-mono tabular-nums">{{
                                money(t.amount, t.type === 'income' ? '+' : '−')
                            }}</span>
                        </Link>
                    </li>
                </ul>
            </section>

            <!-- System -->
            <Link
                :href="notesRoute.index().url"
                class="bg-card hover:bg-control flex flex-col gap-3 rounded-lg p-6 transition-colors"
            >
                <BookOpen :size="20" class="text-accent-text" aria-hidden="true" />
                <p class="font-mono text-[28px] leading-none tabular-nums">{{ notesData.total }}</p>
                <p class="text-ink-muted text-[13px]">
                    notes · {{ notesData.public }} public · {{ notesData.favorite }} favorite
                </p>
            </Link>
            <Link
                :href="tempUploadRoute.index().url"
                class="bg-card hover:bg-control flex flex-col gap-3 rounded-lg p-6 transition-colors"
            >
                <HardDrive :size="20" class="text-accent-text" aria-hidden="true" />
                <p class="font-mono text-[28px] leading-none tabular-nums">{{ bytes(storage.bytes) }}</p>
                <p class="text-ink-muted text-[13px]">in {{ storage.files }} files</p>
            </Link>
            <Link
                :href="apiKeysRoute.index().url"
                class="bg-card hover:bg-control flex flex-col gap-3 rounded-lg p-6 transition-colors"
            >
                <Key :size="20" class="text-accent-text" aria-hidden="true" />
                <p class="font-mono text-[28px] leading-none tabular-nums">{{ apiKeys.active }}</p>
                <p class="text-ink-muted text-[13px]">
                    active API keys{{ apiKeys.revoked ? ` · ${apiKeys.revoked} revoked` : '' }}
                </p>
            </Link>
            <div class="bg-tile-lime text-ink-on-bright flex flex-col justify-between gap-4 rounded-lg p-6">
                <p class="section-title">Shortcuts</p>
                <div class="flex flex-wrap gap-2">
                    <Link
                        href="/excalidraw/new"
                        class="bg-ink-on-bright text-tile-lime inline-flex h-9 items-center gap-1.5 rounded-pill px-3.5 text-[13px] font-medium"
                        ><Plus :size="15" /> Drawing</Link
                    >
                    <template v-if="user?.is_admin">
                        <a
                            v-for="l in adminLinks"
                            :key="l.href"
                            :href="l.href"
                            class="inline-flex h-9 items-center gap-1.5 rounded-pill bg-[color-mix(in_oklab,var(--ink-on-bright)_12%,transparent)] px-3.5 text-[13px] font-medium"
                        >
                            <component :is="l.icon" :size="15" /> {{ l.title }}
                        </a>
                    </template>
                </div>
            </div>
        </div>
    </FluidAppLayout>
</template>

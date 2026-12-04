<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import {
    ArrowDownLeft,
    ArrowUpRight,
    BookOpen,
    CornerDownLeft,
    Globe,
    Hash,
    History,
    Lock,
    Monitor,
    Moon,
    PenLine,
    Pin,
    Search,
    Sun,
    Wallet,
    Zap,
} from '@lucide/vue';
import { FocusScope } from 'reka-ui';
import type { Component } from 'vue';
import { computed, nextTick, onUnmounted, ref, watch } from 'vue';
import { useCommandPalette } from '@/composables/useCommandPalette';
import { useTheme } from '@/composables/useTheme';
import { destinationGroups, newItems, settingsItem } from '@/config/nav';
import { formatIDR } from '@/lib/money';
import { linkHost } from '@/lib/noteText';
import { matchScore, parseQuickMoney, parseScope, type PaletteScope } from '@/lib/palette';
import { resolveTagColor } from '@/lib/tagColor';
import { search as searchRoute } from '@/routes';
import financeRoute from '@/routes/finance';
import notesRoute from '@/routes/notes';

const { isOpen, close } = useCommandPalette();
const { setMode } = useTheme();

// ---------------------------------------------------------------- types
type Kind = 'page' | 'create' | 'note' | 'tag' | 'money' | 'action' | 'capture';

interface NoteHit {
    id: string;
    name: string;
    link: string | null;
    excerpt: string;
    is_public: boolean;
    is_pinned: boolean;
    updated: string | null;
    tags: { name: string; color: string | null }[];
}
interface TagHit {
    id: string;
    name: string;
    color: string | null;
    notes_count: number;
}
interface MoneyHit {
    id: string;
    type: 'income' | 'expense';
    amount: number;
    description: string | null;
    date: string | null;
}

interface Entry {
    id: string;
    kind: Kind;
    label: string;
    hint?: string;
    icon: Component;
    /** Background of the icon chip; a CSS color or a tile token. */
    tone: string;
    toneInk?: 'dark' | 'bright';
    href?: string;
    external?: boolean;
    run?: () => void;
    note?: NoteHit;
    tag?: TagHit;
    money?: MoneyHit;
    body?: string;
}

interface Section {
    id: string;
    title: string;
    entries: Entry[];
}

// ---------------------------------------------------------------- static entries
const PAGE_BLURB: Record<string, string> = {
    dashboard: 'Today at a glance: recent notes, money this month and shortcuts.',
    notes: 'Your notebook. Write, pin and tag notes, and keep links with their summaries.',
    drawings: 'Excalidraw boards for sketches and diagrams.',
    finance: 'The ledger: money in and out, month by month.',
    tags: 'Every tag and how many notes use it.',
    summarizer: 'Paste a link and get the short version.',
    'temp-upload': 'Share files that delete themselves after 24 hours.',
    spotify: 'The Spotify connection behind “now playing” on fariz.dev.',
    backups: 'Database snapshots on S3: back up, restore and schedule.',
    'api-keys': 'Keys for the apps that read and write Soul data.',
    settings: 'Profile, password and appearance.',
};

const pages: Entry[] = [...destinationGroups.flatMap((g) => g.items), settingsItem].map((i) => ({
    id: `page:${i.id}`,
    kind: 'page',
    label: i.title,
    icon: i.icon,
    tone: 'var(--tile-deep)',
    toneInk: 'dark',
    href: i.href,
    external: i.external,
    body: PAGE_BLURB[i.id],
}));

const creates: Entry[] = newItems.map((i) => ({
    id: `create:${i.id}`,
    kind: 'create',
    label: i.title,
    icon: PenLine,
    tone: 'var(--accent)',
    toneInk: 'bright',
    href: i.href,
    external: i.external,
    body: i.id === 'new-drawing' ? 'Opens a blank board in Excalidraw.' : `Opens the form for a ${i.title.slice(4)}.`,
}));

const actions: Entry[] = [
    {
        id: 'action:dark',
        label: 'Use dark theme',
        icon: Moon,
        run: () => setMode('dark'),
        body: 'Switch Soul to the dark theme on this device.',
    },
    {
        id: 'action:light',
        label: 'Use light theme',
        icon: Sun,
        run: () => setMode('light'),
        body: 'Switch Soul to the light theme on this device.',
    },
    {
        id: 'action:system',
        label: 'Match system theme',
        icon: Monitor,
        run: () => setMode('system'),
        body: 'Follow the light or dark setting of your device.',
    },
].map((a) => ({ ...a, kind: 'action' as const, tone: 'var(--tile-lilac)', toneInk: 'bright' as const }));

// ---------------------------------------------------------------- scope chips
const SCOPES: { id: PaletteScope; label: string; prefix?: string }[] = [
    { id: 'all', label: 'Everything' },
    { id: 'notes', label: 'Notes' },
    { id: 'tags', label: 'Tags', prefix: '#' },
    { id: 'money', label: 'Money', prefix: '$' },
    { id: 'actions', label: 'Actions', prefix: '>' },
];

const query = ref('');
const chip = ref<PaletteScope>('all');
const scope = computed(() => chip.value);
const term = computed(() => query.value.trim());

// A typed prefix (#, $, >) turns into the scope chip and leaves the input,
// so the chip and the text never say the same thing twice.
watch(query, (q) => {
    const parsed = parseScope(q);
    if (parsed.scope === 'all') return;
    chip.value = parsed.scope;
    query.value = q.trimStart().slice(1).trimStart();
});

function pickScope(id: PaletteScope) {
    chip.value = id;
    selected.value = 0;
    inputRef.value?.focus();
}

// ---------------------------------------------------------------- recent
const RECENT_KEY = 'soul:palette-recent';
type RecentEntry = Pick<Entry, 'id' | 'kind' | 'label' | 'hint' | 'href' | 'external' | 'tone' | 'toneInk' | 'body'>;
const recent = ref<RecentEntry[]>([]);

function loadRecent() {
    try {
        recent.value = JSON.parse(localStorage.getItem(RECENT_KEY) ?? '[]');
    } catch {
        recent.value = [];
    }
}
function remember(e: Entry) {
    if (!e.href || e.kind === 'create' || e.kind === 'capture') return;
    const item: RecentEntry = {
        id: e.id,
        kind: e.kind,
        label: e.label,
        hint: e.hint,
        href: e.href,
        external: e.external,
        tone: e.tone,
        toneInk: e.toneInk,
        body: e.body ?? e.note?.excerpt,
    };
    const next = [item, ...recent.value.filter((r) => r.id !== e.id)].slice(0, 5);
    recent.value = next;
    try {
        localStorage.setItem(RECENT_KEY, JSON.stringify(next));
    } catch {
        /* storage full or blocked: recents are a nicety */
    }
}
const KIND_ICON: Record<Kind, Component> = {
    page: BookOpen,
    create: PenLine,
    note: BookOpen,
    tag: Hash,
    money: Wallet,
    action: Zap,
    capture: Zap,
};
const recentEntries = computed<Entry[]>(() =>
    recent.value.map((r) => ({ ...r, icon: pages.find((p) => p.id === r.id)?.icon ?? KIND_ICON[r.kind] })),
);

// ---------------------------------------------------------------- remote search
const notes = ref<NoteHit[]>([]);
const tags = ref<TagHit[]>([]);
const money = ref<MoneyHit[]>([]);
const loading = ref(false);
let timer: ReturnType<typeof setTimeout> | undefined;
let ctrl: AbortController | undefined;

const remoteScope = computed(() => (scope.value === 'actions' ? null : scope.value));
const wantsRemote = computed(() => remoteScope.value !== null && (term.value.length >= 2 || scope.value === 'tags'));

async function runSearch(q: string, s: string) {
    ctrl?.abort();
    ctrl = new AbortController();
    loading.value = true;
    try {
        const res = await fetch(searchRoute.url({ query: { q, scope: s } }), {
            signal: ctrl.signal,
            headers: { Accept: 'application/json', 'X-Requested-With': 'XMLHttpRequest' },
            credentials: 'same-origin',
        });
        if (!res.ok) throw new Error(String(res.status));
        const json = await res.json();
        notes.value = json.notes ?? [];
        tags.value = json.tags ?? [];
        money.value = json.transactions ?? [];
        loading.value = false;
    } catch (e) {
        if ((e as Error).name === 'AbortError') return;
        notes.value = [];
        tags.value = [];
        money.value = [];
        loading.value = false;
    }
}

watch([term, remoteScope], ([t, s]) => {
    selected.value = 0;
    clearTimeout(timer);
    if (!wantsRemote.value) {
        ctrl?.abort();
        loading.value = false;
        notes.value = [];
        tags.value = [];
        money.value = [];
        return;
    }
    loading.value = true;
    timer = setTimeout(() => runSearch(t, s!), 160);
});

// ---------------------------------------------------------------- sections
const noteEntry = (n: NoteHit): Entry => ({
    id: `note:${n.id}`,
    kind: 'note',
    label: n.name,
    hint: n.link ? linkHost(n.link) : (n.updated ?? undefined),
    icon: BookOpen,
    tone: 'var(--tile-violet)',
    toneInk: 'dark',
    href: notesRoute.show(n.id).url,
    note: n,
});
const tagEntry = (t: TagHit): Entry => ({
    id: `tag:${t.id}`,
    kind: 'tag',
    label: t.name,
    hint: `${t.notes_count} ${t.notes_count === 1 ? 'note' : 'notes'}`,
    icon: Hash,
    tone: resolveTagColor(t.color),
    toneInk: 'bright',
    href: notesRoute.index({ query: { tag: t.id } }).url,
    tag: t,
});
const moneyEntry = (m: MoneyHit): Entry => ({
    id: `money:${m.id}`,
    kind: 'money',
    label: m.description || (m.type === 'income' ? 'Income' : 'Expense'),
    hint: formatIDR(m.amount, { sign: m.type === 'income' ? '+' : '−' }),
    icon: m.type === 'income' ? ArrowDownLeft : ArrowUpRight,
    tone: m.type === 'income' ? 'var(--live)' : 'var(--tile-lime)',
    toneInk: 'bright',
    href: financeRoute.index({ query: { edit: m.id } }).url,
    money: m,
});

const today = () => new Date().toLocaleDateString('en-CA');

const captures = computed<Entry[]>(() => {
    const t = term.value;
    if (!t || scope.value === 'actions' || scope.value === 'tags') return [];
    const out: Entry[] = [];
    const quick = parseQuickMoney(t);
    if (quick && (scope.value === 'all' || scope.value === 'money')) {
        const amount = formatIDR(quick.amount);
        out.push({
            id: 'capture:money',
            kind: 'capture',
            label: `Record ${quick.type === 'income' ? 'income' : 'an expense'} of ${amount}`,
            hint: quick.description,
            icon: quick.type === 'income' ? ArrowDownLeft : ArrowUpRight,
            tone: 'var(--accent)',
            toneInk: 'bright',
            body: `Adds “${quick.description}” to the ledger as ${quick.type === 'income' ? 'income' : 'an expense'} of ${amount}, dated today.`,
            run: () =>
                router.post(
                    financeRoute.store().url,
                    { ...quick, transaction_date: today() },
                    { preserveScroll: true, preserveState: true },
                ),
        });
    }
    if (scope.value === 'all' || scope.value === 'notes') {
        out.push({
            id: 'capture:note',
            kind: 'capture',
            label: `Write a note called “${t}”`,
            icon: PenLine,
            tone: 'var(--accent)',
            toneInk: 'bright',
            body: 'Creates a private note with this title and opens it, so you can keep writing.',
            run: () => router.post(notesRoute.store().url, { name: t.slice(0, 255) }),
        });
    }
    if (scope.value === 'money') {
        out.push({
            id: 'capture:ledger-search',
            kind: 'capture',
            label: `Search the ledger for “${t}”`,
            icon: Search,
            tone: 'var(--tile-deep)',
            toneInk: 'dark',
            href: financeRoute.index({ query: { search: t, all: 1 } }).url,
            body: 'Opens the ledger across every month, filtered to this text.',
        });
    }
    return out;
});

const ranked = (list: Entry[], t: string) =>
    list
        .map((e) => ({ e, s: matchScore(e.label, t) }))
        .filter((x) => x.s > 0)
        .sort((a, b) => b.s - a.s)
        .map((x) => x.e);

const sections = computed<Section[]>(() => {
    const t = term.value;
    const s = scope.value;
    const out: Section[] = [];
    const push = (id: string, title: string, entries: Entry[]) => entries.length && out.push({ id, title, entries });

    if (s === 'all' && !t) {
        push('recent', 'Jump back in', recentEntries.value);
        push('pages', 'Go to', pages);
        push('create', 'Create', creates);
        return out;
    }
    if (s === 'all') {
        push('pages', 'Pages', ranked([...pages, ...creates], t).slice(0, 5));
        push('notes', 'Notes', notes.value.map(noteEntry));
        push('tags', 'Tags', tags.value.map(tagEntry));
        push('money', 'Money', money.value.map(moneyEntry));
        push('actions', 'Actions', ranked(actions, t));
    }
    if (s === 'notes') push('notes', 'Notes', notes.value.map(noteEntry));
    if (s === 'tags') push('tags', t ? 'Tags' : 'Most used tags', tags.value.map(tagEntry));
    if (s === 'money') push('money', 'Transactions', money.value.map(moneyEntry));
    if (s === 'actions') push('actions', 'Actions', ranked(actions, t));
    push('capture', 'Quick capture', captures.value);
    return out;
});

const flat = computed(() => sections.value.flatMap((s) => s.entries));
const selected = ref(0);
const active = computed<Entry | undefined>(() => flat.value[selected.value]);
const indexOf = (e: Entry) => flat.value.indexOf(e);

watch(flat, (list) => {
    if (selected.value >= list.length) selected.value = Math.max(0, list.length - 1);
});

const emptyHint = computed(() => {
    if (loading.value || flat.value.length) return null;
    if (scope.value === 'notes' && term.value.length < 2) return 'Type at least two letters to search your notes.';
    if (scope.value === 'money' && term.value.length < 2)
        return 'Search transactions, or type “25k kopi” to record one.';
    return `Nothing matches “${term.value}”.`;
});

// ---------------------------------------------------------------- highlight
function segments(label: string): { text: string; hit: boolean }[] {
    const t = term.value.toLowerCase();
    const at = t ? label.toLowerCase().indexOf(t) : -1;
    if (at < 0) return [{ text: label, hit: false }];
    return [
        { text: label.slice(0, at), hit: false },
        { text: label.slice(at, at + t.length), hit: true },
        { text: label.slice(at + t.length), hit: false },
    ].filter((s) => s.text);
}

// ---------------------------------------------------------------- open / close
const inputRef = ref<HTMLInputElement | null>(null);
const listRef = ref<HTMLElement | null>(null);

watch(isOpen, (open) => {
    if (open) {
        query.value = '';
        chip.value = 'all';
        selected.value = 0;
        loadRecent();
        document.body.style.overflow = 'hidden';
    } else {
        document.body.style.overflow = '';
        ctrl?.abort();
        clearTimeout(timer);
    }
});

onUnmounted(() => {
    document.body.style.overflow = '';
    ctrl?.abort();
    clearTimeout(timer);
});

function run(e: Entry | undefined, newTab = false) {
    if (!e) return;
    if (newTab && e.href) {
        window.open(e.href, '_blank', 'noopener');
        return;
    }
    remember(e);
    close();
    if (e.run) e.run();
    else if (e.href && e.external) window.location.assign(e.href);
    else if (e.href) router.visit(e.href);
}

function move(delta: number) {
    const n = flat.value.length;
    if (!n) return;
    selected.value = (selected.value + delta + n) % n;
    nextTick(() =>
        listRef.value?.querySelector<HTMLElement>('[data-active="true"]')?.scrollIntoView({ block: 'nearest' }),
    );
}

function cycleScope(delta: number) {
    const i = SCOPES.findIndex((s) => s.id === scope.value);
    pickScope(SCOPES[(i + delta + SCOPES.length) % SCOPES.length].id);
}

function onKeydown(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') {
        e.preventDefault();
        move(1);
    } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        move(-1);
    } else if (e.key === 'Enter') {
        e.preventDefault();
        run(active.value, e.metaKey || e.ctrlKey);
    } else if (e.key === 'Tab') {
        e.preventDefault();
        cycleScope(e.shiftKey ? -1 : 1);
    } else if (e.key === 'Backspace' && query.value === '' && chip.value !== 'all') {
        e.preventDefault();
        chip.value = 'all';
    }
}

const onMountAutoFocus = (e: Event) => {
    e.preventDefault();
    nextTick(() => inputRef.value?.focus());
};

const inkClass = (e: Pick<Entry, 'toneInk'>) => (e.toneInk === 'dark' ? 'text-ink-on-dark' : 'text-ink-on-bright');
const activeScope = computed(() => SCOPES.find((s) => s.id === scope.value)!);
const placeholder = computed(
    () =>
        ({
            all: 'Search Soul, or type 25k kopi',
            notes: 'Search note titles, text and links',
            tags: 'Find a tag',
            money: 'Search transactions, or type 25k kopi',
            actions: 'Run an action',
        })[scope.value],
);
</script>

<template>
    <Teleport to="body">
        <Transition name="spot">
            <div
                v-if="isOpen"
                class="spot fixed inset-0 z-[100] flex justify-center px-3 pt-3 sm:px-6 sm:pt-[9vh]"
                @click.self="close"
            >
                <div class="spot-veil absolute inset-0 -z-10" aria-hidden="true" @click="close" />

                <FocusScope trapped as-child @mount-auto-focus="onMountAutoFocus">
                    <div
                        class="spot-panel flex w-full max-w-[860px] flex-col gap-2.5"
                        role="dialog"
                        aria-modal="true"
                        aria-label="Search Soul"
                    >
                        <!-- The pill -->
                        <div
                            class="bg-raised shadow-pop flex h-16 shrink-0 items-center gap-3 rounded-pill pl-5 pr-3 sm:h-[72px] sm:pl-6"
                        >
                            <span class="spot-orb" :data-busy="loading || undefined" aria-hidden="true"
                                ><Search :size="18"
                            /></span>
                            <span
                                v-if="scope !== 'all'"
                                class="bg-ink text-canvas inline-flex h-8 shrink-0 items-center rounded-pill px-3 text-[13px] font-medium"
                            >
                                {{ activeScope.label }}
                            </span>
                            <input
                                ref="inputRef"
                                v-model="query"
                                type="text"
                                role="combobox"
                                aria-autocomplete="list"
                                aria-controls="spot-list"
                                :aria-expanded="true"
                                :aria-activedescendant="active ? `spot-${active.id}` : undefined"
                                :placeholder="placeholder"
                                spellcheck="false"
                                autocomplete="off"
                                class="placeholder:text-ink-muted min-w-0 flex-1 bg-transparent text-[18px] tracking-[-0.01em] outline-none sm:text-[22px]"
                                @keydown="onKeydown"
                            />
                            <span class="hidden sm:inline-flex"><kbd class="spot-key">esc</kbd></span>
                            <button
                                type="button"
                                class="text-ink-muted hover:text-ink h-10 shrink-0 rounded-pill px-3 text-[14px] font-medium sm:hidden"
                                @click="close"
                            >
                                Cancel
                            </button>
                        </div>

                        <!-- The sheet -->
                        <div
                            class="spot-sheet bg-card shadow-pop flex max-h-[min(600px,calc(100dvh-7rem))] min-h-0 flex-col overflow-hidden rounded-lg sm:max-h-[min(560px,72vh)]"
                        >
                            <!-- Scope rail -->
                            <div
                                class="flex shrink-0 items-center gap-1 overflow-x-auto px-3 pt-3"
                                role="tablist"
                                aria-label="Search in"
                            >
                                <button
                                    v-for="s in SCOPES"
                                    :key="s.id"
                                    type="button"
                                    role="tab"
                                    tabindex="-1"
                                    :aria-selected="scope === s.id"
                                    class="spot-chip"
                                    @mousedown.prevent
                                    @click="pickScope(s.id)"
                                >
                                    {{ s.label }}
                                    <span v-if="s.prefix" class="spot-chip-prefix" aria-hidden="true">{{
                                        s.prefix
                                    }}</span>
                                </button>
                            </div>

                            <div class="grid min-h-0 flex-1 md:grid-cols-[minmax(0,1fr)_minmax(0,300px)]">
                                <!-- Results -->
                                <div
                                    id="spot-list"
                                    ref="listRef"
                                    role="listbox"
                                    aria-label="Results"
                                    class="min-h-0 overflow-y-auto overscroll-contain px-3 pb-3 pt-2"
                                >
                                    <section v-for="sec in sections" :key="sec.id" class="mt-2 first:mt-0">
                                        <h3 class="text-ink-muted px-3 pb-1 pt-2 text-[12px] font-medium">
                                            {{ sec.title }}
                                        </h3>
                                        <div
                                            v-for="e in sec.entries"
                                            :id="`spot-${e.id}`"
                                            :key="e.id"
                                            role="option"
                                            :aria-selected="indexOf(e) === selected"
                                            :data-active="indexOf(e) === selected"
                                            class="spot-row"
                                            @click="run(e)"
                                            @mousemove="selected = indexOf(e)"
                                        >
                                            <span
                                                class="spot-chipicon"
                                                :class="inkClass(e)"
                                                :style="{ background: e.tone }"
                                                aria-hidden="true"
                                            >
                                                <History v-if="sec.id === 'recent'" :size="15" />
                                                <component :is="e.icon" v-else :size="15" />
                                            </span>
                                            <span class="min-w-0 flex-1 truncate text-[15px]">
                                                <template
                                                    v-for="(seg, i) in e.kind === 'capture'
                                                        ? [{ text: e.label, hit: false }]
                                                        : segments(e.label)"
                                                    :key="i"
                                                >
                                                    <mark v-if="seg.hit" class="spot-hit">{{ seg.text }}</mark>
                                                    <template v-else>{{ seg.text }}</template>
                                                </template>
                                            </span>
                                            <span
                                                v-if="e.hint"
                                                class="text-ink-muted max-w-[40%] shrink-0 truncate text-[13px] tabular-nums"
                                                :class="e.money?.type === 'income' ? '!text-live' : ''"
                                                >{{ e.hint }}</span
                                            >
                                            <CornerDownLeft
                                                v-if="indexOf(e) === selected"
                                                :size="14"
                                                class="text-ink-muted hidden shrink-0 sm:block"
                                                aria-hidden="true"
                                            />
                                        </div>
                                    </section>

                                    <div
                                        v-if="loading && !flat.length"
                                        class="flex flex-col gap-2 p-3"
                                        role="status"
                                        aria-label="Searching"
                                    >
                                        <span
                                            v-for="w in ['70%', '52%', '64%']"
                                            :key="w"
                                            class="fz-skeleton h-9 rounded-md"
                                            :style="{ width: w }"
                                        />
                                    </div>
                                    <p v-else-if="emptyHint" class="text-ink-muted px-3 py-12 text-center text-[14px]">
                                        {{ emptyHint }}
                                    </p>
                                </div>

                                <!-- Lens: what Enter will open -->
                                <aside
                                    class="bg-sunken m-3 ml-0 hidden min-h-0 flex-col overflow-hidden rounded-md md:flex"
                                    aria-live="polite"
                                >
                                    <Transition name="lens" mode="out-in">
                                        <div v-if="active" :key="active.id" class="flex min-h-0 flex-1 flex-col p-5">
                                            <span
                                                class="spot-lens-tile"
                                                :class="inkClass(active)"
                                                :style="{ background: active.tone }"
                                                aria-hidden="true"
                                            >
                                                <component :is="active.icon" :size="26" />
                                            </span>
                                            <p class="text-title mt-5 line-clamp-3 break-words">{{ active.label }}</p>

                                            <!-- Note -->
                                            <template v-if="active.note">
                                                <p
                                                    class="text-ink-muted mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 text-[12px]"
                                                >
                                                    <span class="inline-flex items-center gap-1">
                                                        <Globe v-if="active.note.is_public" :size="12" /><Lock
                                                            v-else
                                                            :size="12"
                                                        />
                                                        {{ active.note.is_public ? 'Public' : 'Private' }}
                                                    </span>
                                                    <span
                                                        v-if="active.note.is_pinned"
                                                        class="inline-flex items-center gap-1"
                                                        ><Pin :size="12" /> Pinned</span
                                                    >
                                                    <span v-if="active.note.updated"
                                                        >Edited {{ active.note.updated }}</span
                                                    >
                                                </p>
                                                <p
                                                    v-if="active.note.link"
                                                    class="text-accent-text mt-3 truncate font-mono text-[12px]"
                                                >
                                                    {{ linkHost(active.note.link) }}
                                                </p>
                                                <p
                                                    class="text-ink mt-3 line-clamp-[7] min-h-0 text-[14px] leading-relaxed"
                                                >
                                                    {{ active.note.excerpt || 'No text yet.' }}
                                                </p>
                                                <div
                                                    v-if="active.note.tags.length"
                                                    class="mt-auto flex flex-wrap gap-1.5 pt-4"
                                                >
                                                    <span
                                                        v-for="t in active.note.tags"
                                                        :key="t.name"
                                                        class="bg-control inline-flex items-center gap-1.5 rounded-pill px-2.5 py-1 text-[12px]"
                                                    >
                                                        <span
                                                            class="size-2 rounded-pill"
                                                            :style="{ background: resolveTagColor(t.color) }"
                                                            aria-hidden="true"
                                                        />{{ t.name }}
                                                    </span>
                                                </div>
                                            </template>

                                            <!-- Tag -->
                                            <template v-else-if="active.tag">
                                                <p class="text-display mt-4 tabular-nums">
                                                    {{ active.tag.notes_count }}
                                                </p>
                                                <p class="text-ink-muted text-[13px]">
                                                    {{ active.tag.notes_count === 1 ? 'note uses' : 'notes use' }} this
                                                    tag. Enter shows them in the notebook.
                                                </p>
                                            </template>

                                            <!-- Transaction -->
                                            <template v-else-if="active.money">
                                                <p
                                                    class="text-display mt-4 tabular-nums"
                                                    :class="active.money.type === 'income' ? 'text-live' : ''"
                                                >
                                                    {{
                                                        formatIDR(active.money.amount, {
                                                            sign: active.money.type === 'income' ? '+' : '−',
                                                        })
                                                    }}
                                                </p>
                                                <p class="text-ink-muted text-[13px]">
                                                    {{ active.money.type === 'income' ? 'Income' : 'Expense' }}
                                                    <template v-if="active.money.date"
                                                        >on
                                                        {{
                                                            new Date(
                                                                `${active.money.date}T00:00:00`,
                                                            ).toLocaleDateString('en-GB', {
                                                                day: 'numeric',
                                                                month: 'long',
                                                                year: 'numeric',
                                                            })
                                                        }}</template
                                                    >
                                                </p>
                                            </template>

                                            <p
                                                v-else-if="active.body"
                                                class="text-ink-muted mt-2 text-[14px] leading-relaxed"
                                            >
                                                {{ active.body }}
                                            </p>

                                            <p class="text-ink-muted mt-auto flex items-center gap-2 pt-5 text-[12px]">
                                                <kbd class="spot-key">↵</kbd>
                                                {{ active.run ? (active.kind === 'capture' ? 'Save' : 'Run') : 'Open' }}
                                                <template v-if="active.href && !active.run">
                                                    <kbd class="spot-key ml-2">⌘↵</kbd> New tab
                                                </template>
                                            </p>
                                        </div>
                                    </Transition>
                                </aside>
                            </div>

                            <!-- Key hints -->
                            <footer
                                class="text-ink-muted hidden shrink-0 items-center gap-5 px-6 pb-3 pt-1 text-[12px] sm:flex"
                            >
                                <span class="flex items-center gap-1.5"
                                    ><kbd class="spot-key">↑</kbd><kbd class="spot-key">↓</kbd> Move</span
                                >
                                <span class="flex items-center gap-1.5"
                                    ><kbd class="spot-key">tab</kbd> Switch scope</span
                                >
                                <span class="flex items-center gap-1.5"
                                    ><kbd class="spot-key">#</kbd><kbd class="spot-key">$</kbd
                                    ><kbd class="spot-key">&gt;</kbd> Jump to tags, money or actions</span
                                >
                            </footer>
                        </div>
                    </div>
                </FocusScope>
            </div>
        </Transition>
    </Teleport>
</template>

<style scoped>
.spot-veil {
    background: color-mix(in oklab, var(--bg-canvas) 55%, transparent);
    backdrop-filter: blur(14px) saturate(1.1);
}

.spot-orb {
    display: inline-flex;
    flex-shrink: 0;
    align-items: center;
    justify-content: center;
    width: 2.25rem;
    height: 2.25rem;
    border-radius: 999px;
    background: var(--accent);
    color: var(--ink-on-bright);
}
.spot-orb[data-busy] {
    animation: spot-pulse 0.9s ease-in-out infinite alternate;
}
@keyframes spot-pulse {
    to {
        box-shadow: 0 0 0 7px color-mix(in oklab, var(--accent) 22%, transparent);
    }
}

.spot-key {
    display: inline-flex;
    min-width: 1.5rem;
    height: 1.5rem;
    align-items: center;
    justify-content: center;
    border-radius: 0.375rem;
    background: var(--bg-control);
    padding-inline: 0.375rem;
    font-family: inherit;
    font-size: 11px;
    color: var(--ink-muted);
}

.spot-chip {
    display: inline-flex;
    height: 2rem;
    flex-shrink: 0;
    align-items: center;
    gap: 0.375rem;
    border-radius: 999px;
    padding-inline: 0.875rem;
    font-size: 13px;
    font-weight: 500;
    color: var(--ink-muted);
    transition:
        background-color 0.15s,
        color 0.15s;
}
.spot-chip:hover {
    color: var(--ink);
    background: var(--bg-control);
}
.spot-chip[aria-selected='true'] {
    background: var(--ink);
    color: var(--bg-canvas);
}
.spot-chip-prefix {
    opacity: 0.55;
    font-variant-numeric: tabular-nums;
}

.spot-row {
    display: flex;
    min-height: 3rem;
    cursor: pointer;
    align-items: center;
    gap: 0.75rem;
    border-radius: 0.875rem;
    padding: 0.375rem 0.75rem 0.375rem 0.375rem;
    color: var(--ink);
}
.spot-row[data-active='true'] {
    background: var(--bg-control);
}
.spot-chipicon {
    display: inline-flex;
    width: 2.25rem;
    height: 2.25rem;
    flex-shrink: 0;
    align-items: center;
    justify-content: center;
    border-radius: 0.625rem;
}
.spot-hit {
    background: transparent;
    color: inherit;
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-decoration-thickness: 2px;
    text-underline-offset: 3px;
}

.spot-lens-tile {
    display: inline-flex;
    width: 4rem;
    height: 4rem;
    flex-shrink: 0;
    align-items: center;
    justify-content: center;
    border-radius: 1.25rem;
}

/* Open: the pill drops in, then the sheet unfolds beneath it. */
.spot-enter-active,
.spot-leave-active {
    transition: opacity 0.18s ease;
}
.spot-enter-active .spot-panel > :first-child {
    transition:
        transform 0.32s cubic-bezier(0.2, 0.9, 0.25, 1.15),
        opacity 0.2s ease;
}
.spot-enter-active .spot-sheet {
    transition:
        clip-path 0.34s cubic-bezier(0.2, 0.8, 0.2, 1) 0.05s,
        opacity 0.2s ease 0.05s;
}
.spot-leave-active .spot-panel {
    transition:
        transform 0.14s ease,
        opacity 0.14s ease;
}
.spot-enter-from,
.spot-leave-to {
    opacity: 0;
}
.spot-enter-from .spot-panel > :first-child {
    transform: translateY(-14px) scale(0.96);
    opacity: 0;
}
.spot-enter-from .spot-sheet {
    clip-path: inset(0 0 100% 0 round 1.5rem);
    opacity: 0;
}
.spot-enter-to .spot-sheet {
    clip-path: inset(0 0 0 0 round 1.5rem);
}
.spot-leave-to .spot-panel {
    transform: translateY(-6px) scale(0.985);
    opacity: 0;
}

.lens-enter-active {
    transition:
        opacity 0.14s ease,
        transform 0.18s ease;
}
.lens-leave-active {
    transition: opacity 0.06s ease;
}
.lens-enter-from {
    opacity: 0;
    transform: translateX(6px);
}
.lens-leave-to {
    opacity: 0;
}

@media (prefers-reduced-motion: reduce) {
    .spot-enter-active,
    .spot-leave-active,
    .spot-enter-active .spot-panel > :first-child,
    .spot-enter-active .spot-sheet,
    .spot-leave-active .spot-panel,
    .lens-enter-active,
    .lens-leave-active {
        transition: none;
    }
    .spot-orb[data-busy] {
        animation: none;
    }
}
</style>

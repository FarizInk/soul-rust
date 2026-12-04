<script setup lang="ts">
import { Head, Link, router, usePage } from '@inertiajs/vue3';
import { ArrowDownUp, BookOpen, Check, ChevronLeft, ChevronRight, SearchX } from '@lucide/vue';
import { DropdownMenuItem } from 'reka-ui';
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import EmptyState from '@/components/ds/EmptyState.vue';
import FilterTabs from '@/components/ds/FilterTabs.vue';
import SearchField from '@/components/ds/SearchField.vue';
import NoteComposer from '@/components/notes/NoteComposer.vue';
import NoteListItem from '@/components/notes/NoteListItem.vue';
import NoteReader from '@/components/notes/NoteReader.vue';
import DockMenu from '@/components/shell/DockMenu.vue';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import { listStep } from '@/lib/listStep';
import { pageUrl } from '@/lib/pageUrl';
import { ignoreShortcut } from '@/lib/shortcuts';
import { resolveTagColor } from '@/lib/tagColor';
import notesRoute from '@/routes/notes';
import type { NoteDetail, NoteFilters, NoteSummary, NoteTag, SummarizeStatus } from '@/types/notes';

const props = defineProps<{
    notes: NoteSummary[];
    pagination: { page: number; limit: number; total: number; totalPages: number };
    filters: NoteFilters;
    allTags: Array<NoteTag & { tag: string }>;
    note: NoteDetail | null;
    summarize_status: SummarizeStatus;
}>();

const page = usePage();

/** Current query string (filters, page), minus one-shot flags. */
const query = computed(() => {
    const params = new URLSearchParams(page.url.split('?')[1] ?? '');
    params.delete('compose');
    const s = params.toString();
    return s ? `?${s}` : '';
});
const indexHref = computed(() => notesRoute.index().url + query.value);
const noteHref = (id: string) => notesRoute.show(id).url + query.value;

// ---- Filters (list-only partial reloads; the open note stays put) ----
const listing = ref(false);
function applyFilters(overrides: Partial<Record<keyof NoteFilters | 'page', string | null>>) {
    const params: Record<string, string> = {};
    const next = { ...props.filters, page: null, ...overrides } as Record<string, string | null>;
    for (const [k, v] of Object.entries(next)) if (v !== null && v !== '' && v !== undefined) params[k] = v;
    if (params.sort_by === 'created_at' && params.sort_order === 'desc') {
        delete params.sort_by;
        delete params.sort_order;
    }
    router.get(window.location.pathname, params, {
        only: ['notes', 'pagination', 'filters'],
        preserveState: true,
        preserveScroll: true,
        replace: true,
        viewTransition: true,
        onStart: () => (listing.value = true),
        onFinish: () => (listing.value = false),
    });
}

type Scope = 'all' | 'public' | 'private' | 'favorites';
const scope = computed<Scope>({
    get: () =>
        props.filters.is_favorite === 'true'
            ? 'favorites'
            : props.filters.is_public === 'true'
              ? 'public'
              : props.filters.is_public === 'false'
                ? 'private'
                : 'all',
    set: (v) =>
        applyFilters({
            is_public: v === 'public' ? 'true' : v === 'private' ? 'false' : null,
            is_favorite: v === 'favorites' ? 'true' : null,
        }),
});
const scopes: Array<{ value: Scope; label: string }> = [
    { value: 'all', label: 'All' },
    { value: 'public', label: 'Public' },
    { value: 'private', label: 'Private' },
    { value: 'favorites', label: 'Favorites' },
];

const search = ref(props.filters.search ?? '');
let searchTimer: ReturnType<typeof setTimeout> | null = null;
watch(search, (v) => {
    if (searchTimer) clearTimeout(searchTimer);
    searchTimer = setTimeout(() => applyFilters({ search: v || null }), 300);
});

const toggleTag = (id: string) => applyFilters({ tag: props.filters.tag === id ? null : id });

const sorts = [
    { label: 'Recently created', by: 'created_at', order: 'desc' },
    { label: 'Recently updated', by: 'updated_at', order: 'desc' },
    { label: 'Name, A to Z', by: 'name', order: 'asc' },
    { label: 'Oldest first', by: 'created_at', order: 'asc' },
];
const activeSort = computed(
    () => sorts.find((s) => s.by === props.filters.sort_by && s.order === props.filters.sort_order) ?? sorts[0],
);

// ---- List ----
const pinned = computed(() => props.notes.filter((n) => n.is_pinned));
const rest = computed(() => props.notes.filter((n) => !n.is_pinned));
const ordered = computed(() => [...pinned.value, ...rest.value]);
const hasFilters = computed(
    () => !!(props.filters.search || props.filters.is_public || props.filters.is_favorite || props.filters.tag),
);

const pageHref = (p: number) => pageUrl(page.url, p);

// ---- Keyboard ----
const searchField = ref<InstanceType<typeof SearchField> | null>(null);
const composer = ref<InstanceType<typeof NoteComposer> | null>(null);

function open(id: string | null) {
    if (!id) return;
    router.visit(noteHref(id), {
        only: ['note', 'summarize_status'],
        preserveState: true,
        preserveScroll: true,
        viewTransition: true,
    });
    nextTick(() => document.querySelector(`[data-note-id="${id}"]`)?.scrollIntoView({ block: 'nearest' }));
}

function onKey(e: KeyboardEvent) {
    if (ignoreShortcut(e)) return;
    const ids = ordered.value.map((n) => n.id);
    const current = props.note?.id ?? null;
    const actions: Record<string, () => void> = {
        '/': () => searchField.value?.focus(),
        n: () => composer.value?.focus(),
        j: () => open(listStep(ids, current, 1)),
        k: () => open(listStep(ids, current, -1)),
        e: () => props.note && router.visit(notesRoute.edit(props.note.id).url),
        p: () =>
            props.note &&
            router.patch(
                notesRoute.togglePin(props.note.id).url,
                {},
                { preserveScroll: true, preserveState: true, viewTransition: true },
            ),
        Escape: () => props.note && router.visit(indexHref.value),
    };
    const run = actions[e.key];
    if (run) {
        e.preventDefault();
        run();
    }
}

onMounted(() => {
    window.addEventListener('keydown', onKey);
    if (new URLSearchParams(window.location.search).has('compose')) composer.value?.focus();
});
onUnmounted(() => window.removeEventListener('keydown', onKey));

const shortcuts = [
    ['n', 'Write a note'],
    ['/', 'Search'],
    ['j k', 'Next, previous'],
    ['e', 'Edit the open note'],
    ['p', 'Pin or unpin'],
    ['esc', 'Close the note'],
];
</script>

<template>
    <Head :title="note ? note.name : 'Notes'" />

    <FluidAppLayout width="wide">
        <div class="grid gap-6 lg:grid-cols-[minmax(340px,420px)_minmax(0,1fr)] lg:items-start xl:gap-8">
            <!-- List -->
            <section
                class="min-w-0 flex-col gap-4 lg:sticky lg:top-6 lg:flex lg:max-h-[calc(100svh-7.5rem)]"
                :class="note ? 'hidden' : 'flex'"
                aria-label="Notes"
            >
                <header class="flex shrink-0 items-end justify-between gap-4 px-1">
                    <h1 class="text-display">Notes</h1>
                    <p class="text-ink-muted pb-1.5 font-mono text-[12px] tabular-nums">{{ pagination.total }} total</p>
                </header>

                <NoteComposer ref="composer" class="shrink-0" />

                <SearchField
                    ref="searchField"
                    class="shrink-0"
                    v-model="search"
                    label="Search notes"
                    placeholder="Search notes"
                    shortcut="/"
                    :pending="listing"
                />

                <div class="flex shrink-0 items-center justify-between gap-3">
                    <FilterTabs v-model="scope" :options="scopes" label="Show" />
                    <DockMenu label="Sort notes" side="bottom" align="end">
                        <template #trigger>
                            <button
                                type="button"
                                class="text-ink-muted hover:bg-control hover:text-ink inline-flex size-9 shrink-0 items-center justify-center rounded-pill"
                                :aria-label="`Sort: ${activeSort.label}`"
                                :title="`Sort: ${activeSort.label}`"
                            >
                                <ArrowDownUp :size="17" />
                            </button>
                        </template>
                        <DropdownMenuItem
                            v-for="s in sorts"
                            :key="s.label"
                            class="fz-menu-item"
                            @select="applyFilters({ sort_by: s.by, sort_order: s.order })"
                        >
                            <Check :size="16" :class="s === activeSort ? '' : 'invisible'" /> {{ s.label }}
                        </DropdownMenuItem>
                    </DockMenu>
                </div>

                <!-- Tag rail: tags are few, so they are one tap away. -->
                <div
                    v-if="allTags.length"
                    class="-mx-1 flex shrink-0 gap-1.5 overflow-x-auto px-1 pb-1 [scrollbar-width:none]"
                    role="group"
                    aria-label="Filter by tag"
                >
                    <button
                        v-for="tag in allTags"
                        :key="tag.id"
                        type="button"
                        :aria-pressed="filters.tag === tag.id"
                        class="inline-flex h-8 shrink-0 items-center gap-2 rounded-pill px-3 text-[13px] transition-colors"
                        :class="filters.tag === tag.id ? 'bg-ink text-card' : 'bg-sunken text-ink-muted hover:text-ink'"
                        @click="toggleTag(tag.id)"
                    >
                        <span
                            class="size-2 rounded-pill"
                            :style="{ background: resolveTagColor(tag.color) }"
                            aria-hidden="true"
                        />
                        {{ tag.name }}
                    </button>
                </div>

                <div
                    class="-mx-1 flex-1 overflow-y-auto px-1 pb-2 lg:min-h-0"
                    :class="{ 'opacity-60 transition-opacity': listing }"
                >
                    <template v-if="ordered.length">
                        <template v-if="pinned.length">
                            <p class="text-ink-muted px-4 pb-1 pt-1 text-[13px] font-medium">Pinned</p>
                            <NoteListItem
                                v-for="n in pinned"
                                :key="n.id"
                                :note="n"
                                :href="noteHref(n.id)"
                                :selected="note?.id === n.id"
                            />
                            <p v-if="rest.length" class="text-ink-muted px-4 pb-1 pt-4 text-[13px] font-medium">
                                Everything else
                            </p>
                        </template>
                        <NoteListItem
                            v-for="n in rest"
                            :key="n.id"
                            :note="n"
                            :href="noteHref(n.id)"
                            :selected="note?.id === n.id"
                        />

                        <nav
                            v-if="pagination.totalPages > 1"
                            class="mt-3 flex items-center justify-between px-2"
                            aria-label="Pages"
                        >
                            <Link
                                v-if="pagination.page > 1"
                                :href="pageHref(pagination.page - 1)"
                                :only="['notes', 'pagination']"
                                preserve-state
                                class="text-ink-muted hover:bg-control hover:text-ink inline-flex size-9 items-center justify-center rounded-pill"
                                aria-label="Previous page"
                                ><ChevronLeft :size="18"
                            /></Link>
                            <span v-else class="size-9" />
                            <span class="text-ink-muted font-mono text-[12px] tabular-nums"
                                >{{ pagination.page }} / {{ pagination.totalPages }}</span
                            >
                            <Link
                                v-if="pagination.page < pagination.totalPages"
                                :href="pageHref(pagination.page + 1)"
                                :only="['notes', 'pagination']"
                                preserve-state
                                class="text-ink-muted hover:bg-control hover:text-ink inline-flex size-9 items-center justify-center rounded-pill"
                                aria-label="Next page"
                                ><ChevronRight :size="18"
                            /></Link>
                            <span v-else class="size-9" />
                        </nav>
                    </template>

                    <EmptyState
                        v-else-if="hasFilters"
                        :icon="SearchX"
                        title="No notes match"
                        body="Try another word, or clear the filters."
                    >
                        <button
                            type="button"
                            class="bg-control hover:bg-control-hover h-9 rounded-pill px-4 text-[13px] font-medium"
                            @click="
                                ((search = ''),
                                applyFilters({ search: null, is_public: null, is_favorite: null, tag: null }))
                            "
                        >
                            Clear filters
                        </button>
                    </EmptyState>
                    <EmptyState
                        v-else
                        :icon="BookOpen"
                        title="Your notebook is empty"
                        body="Write the first note above. Paste a link to save it with a summary."
                    />
                </div>
            </section>

            <!-- Reader -->
            <NoteReader
                v-if="note"
                :key="note.id"
                class="min-w-0"
                :note="note"
                :summarize-status="summarize_status"
                :back-href="indexHref"
            />

            <aside
                v-else
                class="fz-reader bg-tile-void text-ink-on-dark hidden min-h-[calc(100svh-7.5rem)] flex-col justify-between rounded-lg p-10 lg:sticky lg:top-6 lg:flex"
                aria-label="Reader"
            >
                <div>
                    <p class="text-ink-on-dark-muted text-[13px]">Reader</p>
                    <p class="text-display mt-3 max-w-[14ch]">Pick a note to read it here.</p>
                </div>
                <dl class="grid max-w-md grid-cols-[auto_1fr] gap-x-5 gap-y-3 text-sm">
                    <template v-for="[key, what] in shortcuts" :key="key">
                        <dt>
                            <kbd
                                class="bg-tile-deep inline-flex h-7 min-w-7 items-center justify-center rounded-sm px-2 font-mono text-[12px]"
                                >{{ key }}</kbd
                            >
                        </dt>
                        <dd class="text-ink-on-dark-muted self-center">{{ what }}</dd>
                    </template>
                </dl>
            </aside>
        </div>
    </FluidAppLayout>
</template>

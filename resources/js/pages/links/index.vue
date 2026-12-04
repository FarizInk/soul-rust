<script setup lang="ts">
import { Head, router, usePage } from '@inertiajs/vue3';
import { Link2, SearchX } from '@lucide/vue';
import { computed, onMounted, ref, watch } from 'vue';
import EmptyState from '@/components/ds/EmptyState.vue';
import SearchField from '@/components/ds/SearchField.vue';
import LinkComposer from '@/components/links/LinkComposer.vue';
import LinkDetail from '@/components/links/LinkDetail.vue';
import LinkListItem from '@/components/links/LinkListItem.vue';
import ShortLinkFormModal from '@/components/links/ShortLinkFormModal.vue';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import linksRoute from '@/routes/links';
import type { ShortLink, ShortLinkStats, StatsRange } from '@/types/links';

const props = defineProps<{
    links: ShortLink[];
    selected: ShortLink | null;
    stats: ShortLinkStats | null;
    filters: { search: string; range: StatsRange };
    shortBase: string;
}>();

const page = usePage();

/** On small screens the detail replaces the list only when a link was picked explicitly. */
const picked = computed(() => new URL(page.url, 'http://x').searchParams.has('link'));

const totalClicks = computed(() => props.links.reduce((n, l) => n + l.clicks_count, 0));

// ---- Search ----
const search = ref(props.filters.search ?? '');
const loading = ref(false);
let timer: ReturnType<typeof setTimeout> | null = null;
watch(search, () => {
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => {
        router.get(linksRoute.index().url, search.value ? { search: search.value } : {}, {
            only: ['links', 'selected', 'stats', 'filters'],
            preserveState: true,
            preserveScroll: true,
            replace: true,
            onStart: () => (loading.value = true),
            onFinish: () => (loading.value = false),
        });
    }, 250);
});

const query = (extra: Record<string, string>) => ({
    ...(props.filters.search ? { search: props.filters.search } : {}),
    ...(props.filters.range !== '30d' ? { range: props.filters.range } : {}),
    ...extra,
});
const linkHref = (l: ShortLink) => linksRoute.index({ query: query({ link: l.id }) }).url;
const indexHref = computed(() => linksRoute.index({ query: query({}) }).url);

// ---- Modal ----
const modalOpen = ref(false);
const editing = ref<ShortLink | null>(null);
const draftUrl = ref('');
function openCreate(url = '') {
    editing.value = null;
    draftUrl.value = url;
    modalOpen.value = true;
}
function openEdit() {
    editing.value = props.selected;
    modalOpen.value = true;
}

/** A fresh link is copied straight away: making it is almost always so it can be pasted somewhere. */
const justCopiedId = ref<string | null>(null);
async function onCreated(link: ShortLink) {
    try {
        await navigator.clipboard.writeText(link.short_url);
        justCopiedId.value = link.id;
    } catch {
        // Clipboard can be blocked; the Copy link button is right there.
    }
}

onMounted(() => {
    const q = new URLSearchParams(window.location.search);
    if (q.has('new')) {
        openCreate();
        q.delete('new');
        window.history.replaceState(window.history.state, '', window.location.pathname + (q.size ? `?${q}` : ''));
    }
});
</script>

<template>
    <Head :title="selected ? `/s/${selected.slug}` : 'Links'" />

    <FluidAppLayout width="wide">
        <div class="grid gap-6 lg:grid-cols-[minmax(340px,420px)_minmax(0,1fr)] lg:items-start xl:gap-8">
            <!-- List -->
            <section
                class="min-w-0 flex-col gap-4 lg:sticky lg:top-6 lg:flex lg:max-h-[calc(100svh-7.5rem)]"
                :class="picked && selected ? 'hidden' : 'flex'"
                aria-label="Short links"
            >
                <header class="flex shrink-0 items-end justify-between gap-4 px-1">
                    <h1 class="text-display">Links</h1>
                    <p class="pb-1.5 font-mono text-[12px] text-ink-muted tabular-nums">
                        {{ links.length }}
                        {{ links.length === 1 ? 'link' : 'links' }}, {{ totalClicks.toLocaleString() }} clicks
                    </p>
                </header>

                <LinkComposer class="shrink-0" @more="openCreate" @created="onCreated" />

                <SearchField
                    v-if="links.length || filters.search"
                    v-model="search"
                    class="shrink-0"
                    label="Search links"
                    placeholder="Search slug, title or URL"
                    :pending="loading"
                />

                <div
                    class="-mx-1 flex-1 overflow-y-auto px-1 pb-2 lg:min-h-0"
                    :class="{ 'opacity-60 transition-opacity': loading }"
                >
                    <LinkListItem
                        v-for="l in links"
                        :key="l.id"
                        :link="l"
                        :href="linkHref(l)"
                        :selected="selected?.id === l.id"
                    />

                    <EmptyState
                        v-if="!links.length && filters.search"
                        :icon="SearchX"
                        :title="`No link matches “${filters.search}”`"
                        body="Search looks at the slug, the title and the destination."
                    />
                    <EmptyState
                        v-else-if="!links.length"
                        :icon="Link2"
                        title="No short links yet"
                        body="Paste a long URL above and press Enter. You get a short address and a count of every click."
                    />
                </div>
            </section>

            <!-- Detail -->
            <LinkDetail
                v-if="selected && stats"
                :key="selected.id"
                class="min-w-0"
                :class="picked ? '' : 'hidden lg:flex'"
                :link="selected"
                :stats="stats"
                :search="filters.search"
                :back-href="indexHref"
                :just-copied="justCopiedId === selected.id"
                @edit="openEdit"
            />

            <aside
                v-else
                class="hidden min-h-[calc(100svh-7.5rem)] flex-col justify-end rounded-lg bg-tile-void p-10 text-ink-on-dark lg:sticky lg:top-6 lg:flex"
                aria-label="Link details"
            >
                <p class="max-w-[16ch] text-display">Every click on a short link shows up here.</p>
                <p class="mt-4 max-w-md text-sm text-ink-on-dark-muted">
                    Where it came from, which country, what device. Shared as
                    {{ shortBase.replace(/^https?:\/\//, '') }}/your-slug.
                </p>
            </aside>
        </div>

        <ShortLinkFormModal v-model:open="modalOpen" :link="editing" :short-base="shortBase" :initial-url="draftUrl" />
    </FluidAppLayout>
</template>

<script setup lang="ts">
import { Head, Link, router, usePage } from '@inertiajs/vue3';
import { BookOpen, Hash, MoreHorizontal, Pencil, Plus, SearchX, Trash2 } from '@lucide/vue';
import { DropdownMenuItem, DropdownMenuSeparator } from 'reka-ui';
import { computed, onMounted, ref, watch } from 'vue';
import Button from '@/components/ds/Button.vue';
import EmptyState from '@/components/ds/EmptyState.vue';
import FilterTabs from '@/components/ds/FilterTabs.vue';
import SearchField from '@/components/ds/SearchField.vue';
import DockMenu from '@/components/shell/DockMenu.vue';
import TagFormModal from '@/components/tags/TagFormModal.vue';
import type { ManagedTag } from '@/components/tags/TagFormModal.vue';
import { useConfirm } from '@/composables/useConfirm';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import { resolveTagColor } from '@/lib/tagColor';
import { usageShare } from '@/lib/tagUsage';
import notesRoute from '@/routes/notes';
import tagsRoute from '@/routes/tags';

const props = defineProps<{
    tags: ManagedTag[];
    filters: { search: string; order_by: string; order_direction: string };
}>();
const page = usePage();
const confirm = useConfirm();

// ---- Sort + search ----
type Sort = 'used' | 'name' | 'new';
const sortParams: Record<Sort, { order_by: string; order_direction: string }> = {
    used: { order_by: 'notes_count', order_direction: 'desc' },
    name: { order_by: 'name', order_direction: 'asc' },
    new: { order_by: 'created_at', order_direction: 'desc' },
};
const sort = computed<Sort>({
    get: () => (props.filters.order_by === 'name' ? 'name' : props.filters.order_by === 'created_at' ? 'new' : 'used'),
    set: (v) => load({ ...sortParams[v] }),
});
const search = ref(props.filters.search ?? '');
const loading = ref(false);
let timer: ReturnType<typeof setTimeout> | null = null;
watch(search, () => {
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => load({}), 250);
});

function load(overrides: Partial<{ order_by: string; order_direction: string }>) {
    const params: Record<string, string> = { ...sortParams[sort.value], ...overrides };
    if (search.value) params.search = search.value;
    router.get(tagsRoute.index().url, params, {
        only: ['tags', 'filters'],
        preserveState: true,
        preserveScroll: true,
        replace: true,
        viewTransition: true,
        onStart: () => (loading.value = true),
        onFinish: () => (loading.value = false),
    });
}

onMounted(() => {
    const q = new URLSearchParams(window.location.search);
    if (q.has('new')) openCreate();
    const edit = q.get('edit');
    if (edit) {
        const t = props.tags.find((x) => x.tag === edit);
        if (t) openEdit(t);
    }
});

const maxCount = computed(() => Math.max(0, ...props.tags.map((t) => t.notes_count)));
const totalUses = computed(() => props.tags.reduce((n, t) => n + t.notes_count, 0));

// ---- Modal ----
const modalOpen = ref(false);
const editing = ref<ManagedTag | null>(null);
function openCreate() {
    editing.value = null;
    modalOpen.value = true;
}
function openEdit(t: ManagedTag) {
    editing.value = t;
    modalOpen.value = true;
}
watch(modalOpen, (isOpen) => {
    if (!isOpen && /[?&](new|edit)=/.test(page.url)) {
        const q = new URLSearchParams(window.location.search);
        q.delete('new');
        q.delete('edit');
        window.history.replaceState(window.history.state, '', window.location.pathname + (q.size ? `?${q}` : ''));
    }
});

async function destroy(t: ManagedTag) {
    const ok = await confirm({
        title: `Delete "${t.name}"?`,
        body:
            t.notes_count > 0
                ? `It is on ${t.notes_count} ${t.notes_count === 1 ? 'note' : 'notes'}. The notes stay; they just lose this tag.`
                : 'No notes use it.',
        confirmLabel: 'Delete tag',
        tone: 'danger',
    });
    if (ok) router.delete(tagsRoute.destroy(t.tag).url, { preserveScroll: true, viewTransition: true });
}
</script>

<template>
    <Head title="Tags" />

    <FluidAppLayout>
        <header class="flex flex-wrap items-end justify-between gap-4">
            <div>
                <h1 class="text-display">Tags</h1>
                <p class="text-ink-muted mt-2 text-[15px]">
                    {{ tags.length }} {{ tags.length === 1 ? 'tag' : 'tags' }}, used {{ totalUses }} times across your
                    notes.
                </p>
            </div>
            <Button variant="primary" :icon="Plus" @click="openCreate">New tag</Button>
        </header>

        <div class="mt-8 flex flex-col gap-3 sm:flex-row sm:items-center">
            <SearchField
                v-model="search"
                label="Search tags"
                placeholder="Search tags"
                :pending="loading"
                class="sm:max-w-sm sm:flex-1"
            />
            <FilterTabs
                v-model="sort"
                label="Sort tags"
                :options="[
                    { value: 'used', label: 'Most used' },
                    { value: 'name', label: 'A to Z' },
                    { value: 'new', label: 'Newest' },
                ]"
                class="sm:ml-auto"
            />
        </div>

        <ul v-if="tags.length" class="mt-6 flex flex-col gap-2" :class="{ 'opacity-60 transition-opacity': loading }">
            <li
                v-for="t in tags"
                :key="t.id"
                class="bg-card hover:bg-control group relative grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-x-4 gap-y-3 rounded-lg p-3 pr-2 transition-colors duration-fast sm:grid-cols-[auto_minmax(0,14rem)_minmax(0,1fr)_auto] sm:p-4 sm:pr-3"
                :style="{ 'view-transition-name': `tag-${t.id}`, 'view-transition-class': 'note-card' }"
            >
                <span
                    class="inline-flex size-11 items-center justify-center rounded-md"
                    :style="{ background: `color-mix(in oklab, ${resolveTagColor(t.color)} 22%, transparent)` }"
                    aria-hidden="true"
                >
                    <Hash :size="18" :style="{ color: resolveTagColor(t.color) }" />
                </span>

                <Link
                    :href="notesRoute.index({ query: { tag: t.id } }).url"
                    class="min-w-0 after:absolute after:inset-0 after:rounded-lg"
                >
                    <span class="block truncate text-[15px] font-medium">{{ t.name }}</span>
                    <span class="text-ink-muted block truncate font-mono text-[12px]">#{{ t.tag }}</span>
                </Link>

                <!-- Usage: share of the most used tag -->
                <div
                    class="col-span-3 col-start-1 flex items-center gap-3 sm:col-span-1 sm:col-start-3"
                    :title="`${t.notes_count} of ${maxCount} notes`"
                >
                    <span class="bg-sunken relative h-2 flex-1 overflow-hidden rounded-pill" role="presentation">
                        <span
                            class="absolute inset-y-0 left-0 rounded-pill transition-[width] duration-slow ease-soft"
                            :style="{
                                width: `${usageShare(t.notes_count, maxCount)}%`,
                                background: resolveTagColor(t.color),
                            }"
                        />
                    </span>
                    <span class="text-ink-muted w-16 shrink-0 text-right font-mono text-[12px] tabular-nums"
                        >{{ t.notes_count }} {{ t.notes_count === 1 ? 'note' : 'notes' }}</span
                    >
                </div>

                <DockMenu :label="`Actions for ${t.name}`" side="bottom" align="end">
                    <template #trigger>
                        <button
                            type="button"
                            class="text-ink-muted hover:bg-card hover:text-ink relative z-10 col-start-3 row-start-1 inline-flex size-10 items-center justify-center rounded-pill sm:col-start-4"
                            :aria-label="`Actions for ${t.name}`"
                        >
                            <MoreHorizontal :size="18" />
                        </button>
                    </template>
                    <DropdownMenuItem
                        class="fz-menu-item"
                        @select="router.visit(notesRoute.index({ query: { tag: t.id } }).url)"
                        ><BookOpen :size="16" /> Show notes</DropdownMenuItem
                    >
                    <DropdownMenuItem class="fz-menu-item" @select="openEdit(t)"
                        ><Pencil :size="16" /> Edit</DropdownMenuItem
                    >
                    <DropdownMenuSeparator class="bg-control mx-2 my-1.5 h-px" />
                    <DropdownMenuItem class="fz-menu-item !text-negative" @select="destroy(t)"
                        ><Trash2 :size="16" class="!text-negative" /> Delete</DropdownMenuItem
                    >
                </DockMenu>
            </li>
        </ul>

        <EmptyState
            v-else-if="filters.search"
            :icon="SearchX"
            :title="`No tag matches “${filters.search}”`"
            body="Check the spelling, or create it."
        >
            <Button variant="primary" size="sm" :icon="Plus" @click="openCreate">New tag</Button>
        </EmptyState>
        <EmptyState
            v-else
            :icon="Hash"
            title="No tags yet"
            body="Tags group notes by topic or status, like Work or In review."
        >
            <Button variant="primary" size="sm" :icon="Plus" @click="openCreate">Create the first tag</Button>
        </EmptyState>

        <TagFormModal v-model:open="modalOpen" :tag="editing" />
    </FluidAppLayout>
</template>

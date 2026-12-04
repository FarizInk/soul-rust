<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { Globe, PenTool, Plus, Trash2 } from '@lucide/vue';
import { computed, ref } from 'vue';
import Button from '@/components/ds/Button.vue';
import EmptyState from '@/components/ds/EmptyState.vue';
import PageHeader from '@/components/ds/PageHeader.vue';
import SearchField from '@/components/ds/SearchField.vue';
import { useConfirm } from '@/composables/useConfirm';
import { apiFetch } from '@/excalidraw/api';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import excalidraw from '@/routes/excalidraw';

interface Drawing {
    id: string;
    title: string;
    thumbnail: string | null;
    is_public: boolean;
    created_at: string | null;
    updated_at: string | null;
}

const props = defineProps<{ drawings: Drawing[] }>();
const confirm = useConfirm();

// Deleting goes through the JSON API, so the list is kept locally rather than reloaded.
const drawings = ref<Drawing[]>([...props.drawings]);
const search = ref('');
const deleteError = ref('');

const filtered = computed(() => {
    const term = search.value.trim().toLowerCase();
    return term ? drawings.value.filter((d) => d.title.toLowerCase().includes(term)) : drawings.value;
});

async function remove(drawing: Drawing) {
    const ok = await confirm({
        title: `Delete "${drawing.title}"?`,
        body: 'The drawing and its share link are gone for good.',
        confirmLabel: 'Delete drawing',
        tone: 'danger',
    });
    if (!ok) return;

    deleteError.value = '';
    const response = await apiFetch(`/api/drawings/${drawing.id}`, { method: 'DELETE' }).catch(() => null);
    if (!response?.ok) {
        deleteError.value = `Couldn't delete "${drawing.title}". Try again.`;
        return;
    }
    drawings.value = drawings.value.filter((d) => d.id !== drawing.id);
}

const date = (value: string | null) =>
    value
        ? new Date(value).toLocaleDateString('en-GB', {
              day: 'numeric',
              month: 'short',
              year: 'numeric',
              hour: '2-digit',
              minute: '2-digit',
          })
        : '';
</script>

<template>
    <Head title="Drawings" />

    <FluidAppLayout>
        <PageHeader title="Drawings" subtitle="Excalidraw sketches. Changes save on their own while you draw.">
            <template #actions>
                <Button variant="primary" :icon="Plus" :href="excalidraw.new().url">New drawing</Button>
            </template>
        </PageHeader>

        <div v-if="drawings.length" class="mt-8 max-w-md">
            <SearchField v-model="search" label="Search drawings" placeholder="Search drawings" />
        </div>

        <p v-if="deleteError" class="text-negative mt-4 text-sm" role="alert">{{ deleteError }}</p>

        <ul v-if="filtered.length" class="mt-6 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
            <li v-for="d in filtered" :key="d.id" class="group bg-card relative overflow-hidden rounded-lg">
                <Link :href="excalidraw.edit(d.id).url" class="block">
                    <div class="bg-control flex aspect-[16/10] items-center justify-center overflow-hidden">
                        <img
                            v-if="d.thumbnail"
                            :src="d.thumbnail"
                            :alt="d.title"
                            class="size-full object-contain"
                            loading="lazy"
                        />
                        <PenTool v-else :size="32" class="text-ink-muted" aria-hidden="true" />
                    </div>
                    <div class="flex items-center gap-2 p-4 pr-14">
                        <div class="min-w-0 flex-1">
                            <p class="truncate text-[15px] font-medium">{{ d.title }}</p>
                            <p class="text-ink-muted mt-0.5 font-mono text-[12px]">{{ date(d.updated_at) }}</p>
                        </div>
                        <Globe v-if="d.is_public" :size="16" class="text-live shrink-0" aria-label="Public" />
                    </div>
                </Link>
                <button
                    type="button"
                    class="text-ink-muted hover:bg-control hover:text-negative absolute bottom-3 right-3 inline-flex size-9 items-center justify-center rounded-pill transition-colors"
                    :aria-label="`Delete ${d.title}`"
                    @click="remove(d)"
                >
                    <Trash2 :size="16" aria-hidden="true" />
                </button>
            </li>
        </ul>
        <EmptyState
            v-else-if="search"
            class="mt-6"
            :icon="PenTool"
            title="No drawings match"
            :body="`Nothing is called “${search}”.`"
        />
        <EmptyState
            v-else
            class="mt-8"
            :icon="PenTool"
            title="No drawings yet"
            body="Sketch diagrams, flows and ideas with Excalidraw."
        >
            <Button variant="primary" size="sm" :icon="Plus" :href="excalidraw.new().url">New drawing</Button>
        </EmptyState>
    </FluidAppLayout>
</template>

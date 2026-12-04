<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { Globe, Link2, Pin, Star } from '@lucide/vue';
import { computed } from 'vue';
import { excerpt, linkHost } from '@/lib/noteText';
import { resolveTagColor } from '@/lib/tagColor';
import type { NoteSummary } from '@/types/notes';

const props = defineProps<{ note: NoteSummary; href: string; selected: boolean }>();

const preview = computed(() => excerpt(props.note.description, 140) || linkHost(props.note.link));
const date = computed(() =>
    new Date(props.note.updated_at).toLocaleDateString('en-GB', { day: 'numeric', month: 'short' }),
);
</script>

<template>
    <Link
        :href="href"
        :only="['note', 'summarize_status']"
        preserve-state
        preserve-scroll
        view-transition
        class="fz-note-item group relative block rounded-md px-4 py-3.5 outline-offset-0 transition-colors duration-fast"
        :class="selected ? 'bg-control' : 'hover:bg-card'"
        :style="{ 'view-transition-name': `nc-${note.id}`, 'view-transition-class': 'note-card' }"
        :aria-current="selected ? 'true' : undefined"
        :data-note-id="note.id"
    >
        <span v-if="selected" class="bg-accent absolute inset-y-3 left-0 w-1 rounded-pill" aria-hidden="true" />
        <div class="flex items-baseline gap-3">
            <p class="min-w-0 flex-1 truncate text-[15px] font-medium leading-6">{{ note.name }}</p>
            <time class="text-ink-muted shrink-0 font-mono text-[11px] tabular-nums" :datetime="note.updated_at">{{
                date
            }}</time>
        </div>
        <p v-if="preview" class="text-ink-muted mt-1 line-clamp-2 text-[13px] leading-5">{{ preview }}</p>
        <div class="mt-2.5 flex items-center gap-3">
            <div class="flex min-w-0 flex-1 items-center gap-3 overflow-hidden">
                <span
                    v-for="tag in note.tags.slice(0, 3)"
                    :key="tag.id"
                    class="text-ink-muted inline-flex shrink-0 items-center gap-1.5 text-[12px]"
                >
                    <span
                        class="size-2 rounded-pill"
                        :style="{ background: resolveTagColor(tag.color) }"
                        aria-hidden="true"
                    />
                    {{ tag.name }}
                </span>
                <span v-if="note.tags.length > 3" class="text-ink-muted font-mono text-[11px]"
                    >+{{ note.tags.length - 3 }}</span
                >
            </div>
            <span class="text-ink-muted flex shrink-0 items-center gap-1.5">
                <Pin v-if="note.is_pinned" :size="13" class="text-accent-text" aria-label="Pinned" />
                <Star v-if="note.is_favorite" :size="13" class="fill-current text-accent-text" aria-label="Favorite" />
                <Link2 v-if="note.link" :size="13" aria-label="Has a link" />
                <Globe v-if="note.is_public" :size="13" aria-label="Public" />
            </span>
        </div>
    </Link>
</template>

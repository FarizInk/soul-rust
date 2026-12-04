<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import {
    ArrowLeft,
    ExternalLink,
    FileText,
    Globe,
    Image,
    Loader2,
    Lock,
    MoreHorizontal,
    Music,
    Paperclip,
    Pencil,
    Pin,
    RotateCcw,
    Sparkles,
    Star,
    Trash2,
    Video,
} from '@lucide/vue';
import { DropdownMenuItem, DropdownMenuSeparator } from 'reka-ui';
import { computed, onUnmounted, ref, watch } from 'vue';
import Button from '@/components/ds/Button.vue';
import IconButton from '@/components/ds/IconButton.vue';
import DockMenu from '@/components/shell/DockMenu.vue';
import { useConfirm } from '@/composables/useConfirm';
import { excerpt, linkHost } from '@/lib/noteText';
import { sanitizeHtml } from '@/lib/sanitize';
import { resolveTagColor } from '@/lib/tagColor';
import notesRoute from '@/routes/notes';
import tagsRoute from '@/routes/tags';
import type { NoteDetail, SummarizeStatus } from '@/types/notes';

const props = defineProps<{ note: NoteDetail; summarizeStatus: SummarizeStatus; backHref: string }>();
const confirm = useConfirm();

const longDate = (d: string) =>
    new Date(d).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
const time = (d: string) => new Date(d).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
const size = (b: number) =>
    b < 1024 ? `${b} B` : b < 1048576 ? `${(b / 1024).toFixed(1)} KB` : `${(b / 1048576).toFixed(1)} MB`;
const fileIcon = (m: string) =>
    m.startsWith('image/')
        ? Image
        : m.startsWith('video/')
          ? Video
          : m.startsWith('audio/')
            ? Music
            : m.includes('pdf')
              ? FileText
              : Paperclip;

/** Tiptap saves an empty editor as <p></p> — treat markup without text or media as empty. */
const hasBody = computed(
    () => excerpt(props.note.description, 1) !== '' || /<(img|video|iframe)/i.test(props.note.description ?? ''),
);
const body = computed(() => sanitizeHtml(props.note.description));
const isEmpty = computed(() => !hasBody.value && !props.note.link && props.note.files.length === 0);

const togglePin = () =>
    router.patch(
        notesRoute.togglePin(props.note.id).url,
        {},
        { preserveScroll: true, preserveState: true, viewTransition: true },
    );

const destroy = async () => {
    const ok = await confirm({
        title: 'Delete this note?',
        body: `"${props.note.name}" moves to the trash.`,
        confirmLabel: 'Delete note',
        tone: 'danger',
    });
    if (ok) router.delete(notesRoute.destroy(props.note.id).url);
};

// --- Summary polling (link notes) ---
let timer: ReturnType<typeof setInterval> | null = null;
let polls = 0;
const retrying = ref(false);
/** Long summaries fold so the note itself stays in view. */
const summaryLong = computed(() => excerpt(props.note.link_summarize, 700).endsWith('…'));
const summaryOpen = ref(false);
const stop = () => {
    if (timer) clearInterval(timer);
    timer = null;
};
watch(
    () => [props.note.id, props.summarizeStatus, props.note.link_summarize] as const,
    ([, status, summary]) => {
        if (!summary && status === 'pending' && !timer) {
            polls = 0;
            timer = setInterval(() => {
                if (++polls > 180) return stop();
                router.reload({ only: ['note', 'summarize_status'] });
            }, 5000);
        } else if (summary || status !== 'pending') stop();
    },
    { immediate: true },
);
onUnmounted(stop);

const retry = () => {
    retrying.value = true;
    router.post(
        notesRoute.summarize(props.note.id).url,
        {},
        { preserveScroll: true, onFinish: () => (retrying.value = false) },
    );
};
</script>

<template>
    <article class="fz-reader bg-card relative min-h-[60svh] rounded-lg" :style="{ '--vt-name': `nc-${note.id}` }">
        <!-- Toolbar -->
        <div class="bg-card/90 sticky top-0 z-10 flex items-center gap-2 rounded-t-lg px-4 py-3 backdrop-blur sm:px-6">
            <Link
                :href="backHref"
                class="text-ink-muted hover:text-ink -ml-1 inline-flex items-center gap-1 rounded-pill py-2 pr-3 text-sm lg:hidden"
            >
                <ArrowLeft :size="18" aria-hidden="true" /> Notes
            </Link>
            <div class="ml-auto flex items-center gap-1">
                <IconButton
                    :icon="Pin"
                    :label="note.is_pinned ? 'Unpin note' : 'Pin note'"
                    :pressed="note.is_pinned"
                    size="sm"
                    @click="togglePin"
                />
                <Button :href="notesRoute.edit(note.id).url" :icon="Pencil" size="sm">Edit</Button>
                <DockMenu label="More actions" side="bottom" align="end">
                    <template #trigger>
                        <button
                            type="button"
                            class="text-ink-muted hover:bg-control hover:text-ink inline-flex size-9 items-center justify-center rounded-pill"
                            aria-label="More actions"
                        >
                            <MoreHorizontal :size="18" />
                        </button>
                    </template>
                    <DropdownMenuItem
                        v-if="note.link"
                        as="a"
                        :href="note.link"
                        target="_blank"
                        rel="noopener"
                        class="fz-menu-item"
                    >
                        <ExternalLink :size="16" /> Open link
                    </DropdownMenuItem>
                    <DropdownMenuSeparator v-if="note.link" class="bg-control mx-2 my-1.5 h-px" />
                    <DropdownMenuItem class="fz-menu-item !text-negative" @select="destroy"
                        ><Trash2 :size="16" class="!text-negative" /> Delete note</DropdownMenuItem
                    >
                </DockMenu>
            </div>
        </div>

        <div class="mx-auto max-w-[720px] px-5 pb-14 pt-4 sm:px-10 sm:pt-8">
            <!-- Title block -->
            <header>
                <h1 class="text-display text-balance break-words">{{ note.name }}</h1>
                <div class="text-ink-muted mt-4 flex flex-wrap items-center gap-x-4 gap-y-2 text-[13px]">
                    <time :datetime="note.updated_at" class="font-mono text-[12px]"
                        >{{ longDate(note.updated_at) }} · {{ time(note.updated_at) }}</time
                    >
                    <span class="inline-flex items-center gap-1.5">
                        <Globe v-if="note.is_public" :size="14" aria-hidden="true" />
                        <Lock v-else :size="14" aria-hidden="true" />
                        {{ note.is_public ? 'Public' : 'Private' }}
                    </span>
                    <span v-if="note.is_favorite" class="text-accent-text inline-flex items-center gap-1.5">
                        <Star :size="14" class="fill-current" aria-hidden="true" /> Favorite
                    </span>
                </div>
                <div v-if="note.tags.length" class="mt-4 flex flex-wrap gap-2">
                    <Link
                        v-for="tag in note.tags"
                        :key="tag.id"
                        :href="tag.tag ? tagsRoute.show(tag.tag).url : notesRoute.index({ query: { tag: tag.id } }).url"
                        class="bg-sunken hover:bg-control inline-flex h-8 items-center gap-2 rounded-pill pl-3 pr-3.5 text-[13px] transition-colors"
                    >
                        <span
                            class="size-2 rounded-pill"
                            :style="{ background: resolveTagColor(tag.color) }"
                            aria-hidden="true"
                        />
                        {{ tag.name }}
                    </Link>
                </div>
            </header>

            <!-- Link + summary -->
            <section
                v-if="note.link"
                class="bg-tile-void text-ink-on-dark mt-8 rounded-lg p-5 sm:p-6"
                aria-label="Link"
            >
                <a :href="note.link" target="_blank" rel="noopener noreferrer" class="group flex items-center gap-3">
                    <span class="bg-tile-violet inline-flex size-10 shrink-0 items-center justify-center rounded-sm">
                        <ExternalLink :size="18" aria-hidden="true" />
                    </span>
                    <span class="min-w-0">
                        <span class="block text-[15px] font-medium group-hover:underline">{{
                            linkHost(note.link)
                        }}</span>
                        <span class="text-ink-on-dark-muted block truncate font-mono text-[12px]">{{ note.link }}</span>
                    </span>
                </a>
                <div v-if="note.link_summarize" class="mt-5">
                    <p class="text-ink-on-dark-muted mb-2 inline-flex items-center gap-1.5 text-[13px]">
                        <Sparkles :size="14" aria-hidden="true" /> Summary
                    </p>
                    <!-- Plain text from an LLM reading an untrusted page: never v-html. -->
                    <div
                        id="note-summary"
                        class="text-ink-on-dark max-w-none whitespace-pre-line text-[15px] leading-relaxed"
                        :class="summaryLong && !summaryOpen ? 'line-clamp-[8]' : ''"
                    >
                        {{ note.link_summarize }}
                    </div>
                    <button
                        v-if="summaryLong"
                        type="button"
                        class="text-ink-on-dark hover:bg-tile-deep mt-3 inline-flex h-9 items-center rounded-pill bg-[color-mix(in_oklab,var(--ink-on-dark)_10%,transparent)] px-4 text-[13px] font-medium"
                        aria-controls="note-summary"
                        :aria-expanded="summaryOpen"
                        @click="summaryOpen = !summaryOpen"
                    >
                        {{ summaryOpen ? 'Show less' : 'Read the full summary' }}
                    </button>
                </div>
                <p
                    v-else-if="summarizeStatus === 'pending'"
                    class="text-ink-on-dark-muted mt-5 inline-flex items-center gap-2 text-sm"
                    role="status"
                >
                    <span
                        class="bg-live size-2 rounded-pill shadow-[0_0_0_4px_color-mix(in_oklab,var(--live)_25%,transparent)]"
                        aria-hidden="true"
                    />
                    Summarizing this link…
                </p>
                <div v-else class="mt-5 flex items-center justify-between gap-3">
                    <p class="text-ink-on-dark-muted text-sm">
                        {{ summarizeStatus === 'failed' ? 'Summarizing this link failed.' : 'No summary yet.' }}
                    </p>
                    <button
                        type="button"
                        class="bg-tile-violet inline-flex h-9 items-center gap-2 rounded-pill px-4 text-[13px] font-medium disabled:opacity-60"
                        :disabled="retrying"
                        @click="retry"
                    >
                        <Loader2 v-if="retrying" :size="15" class="animate-spin" aria-hidden="true" />
                        <RotateCcw v-else :size="15" aria-hidden="true" />
                        Summarize
                    </button>
                </div>
            </section>

            <!-- Body -->
            <div v-if="hasBody" class="prose mt-8 max-w-none text-[17px]" data-test="note-body" v-html="body" />

            <div v-if="isEmpty" class="bg-sunken mt-8 rounded-lg p-8 text-center">
                <p class="text-title">Nothing written yet</p>
                <p class="text-ink-muted mt-1 text-sm">Add the details, a link or files.</p>
                <Button :href="notesRoute.edit(note.id).url" :icon="Pencil" variant="primary" size="sm" class="mt-5"
                    >Write it</Button
                >
            </div>

            <!-- Files -->
            <section v-if="note.files.length" class="mt-10" aria-label="Attachments">
                <h2 class="section-title mb-3">
                    Attachments <span class="text-ink-muted font-mono text-[12px]">{{ note.files.length }}</span>
                </h2>
                <div class="grid gap-2 sm:grid-cols-2">
                    <a
                        v-for="file in note.files"
                        :key="file.id"
                        :href="file.presigned_url || undefined"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="bg-sunken hover:bg-control flex items-center gap-3 rounded-md p-3 transition-colors"
                    >
                        <span class="bg-control inline-flex size-10 shrink-0 items-center justify-center rounded-sm">
                            <component :is="fileIcon(file.mime_type)" :size="17" aria-hidden="true" />
                        </span>
                        <span class="min-w-0">
                            <span class="block truncate text-sm">{{ file.original_name }}</span>
                            <span class="text-ink-muted font-mono text-[11px]">{{ size(file.size) }}</span>
                        </span>
                    </a>
                </div>
            </section>

            <footer class="text-ink-muted mt-12 flex flex-wrap gap-x-6 gap-y-1 font-mono text-[11px]">
                <span>Created {{ longDate(note.created_at) }}</span>
                <span>Updated {{ longDate(note.updated_at) }} {{ time(note.updated_at) }}</span>
            </footer>
        </div>
    </article>
</template>

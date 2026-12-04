<script setup lang="ts">
import type { InertiaForm } from '@inertiajs/vue3';
import { Link, router, useForm } from '@inertiajs/vue3';
import { ArrowLeft, Check, ExternalLink, FileText, Globe, Link2, Lock, Star } from '@lucide/vue';
import { nextTick, onMounted, onUnmounted, ref } from 'vue';
import Button from '@/components/ds/Button.vue';
import TiptapEditor from '@/components/TiptapEditor.vue';
import { useConfirm } from '@/composables/useConfirm';
import { resolveTagColor } from '@/lib/tagColor';
import tagsRoute from '@/routes/tags';
import type { NoteFile, NoteTag } from '@/types/notes';

export interface NoteFormData {
    name: string;
    link: string;
    description: string;
    is_public: boolean;
    is_favorite: boolean;
    tag_ids: string[];
}

const props = defineProps<{
    initial: NoteFormData;
    allTags: NoteTag[];
    files?: NoteFile[];
    heading: string;
    backHref: string;
    backLabel: string;
    submitLabel: string;
}>();
const emit = defineEmits<{ submit: [form: InertiaForm<NoteFormData>] }>();
const form = useForm<NoteFormData>({ ...props.initial, tag_ids: [...props.initial.tag_ids] });
const confirm = useConfirm();

const title = ref<HTMLTextAreaElement | null>(null);
const grow = () => {
    if (!title.value) return;
    title.value.style.height = 'auto';
    title.value.style.height = `${title.value.scrollHeight}px`;
};

const toggleTag = (id: string) => {
    const i = form.tag_ids.indexOf(id);
    if (i > -1) form.tag_ids.splice(i, 1);
    else form.tag_ids.push(id);
};

const size = (b: number) => (b < 1048576 ? `${(b / 1024).toFixed(1)} KB` : `${(b / 1048576).toFixed(1)} MB`);

// ---- Unsaved-changes guard + ⌘↵ ----
let leaving = false;
const stopBefore = router.on('before', (event) => {
    const v = event.detail.visit;
    if (leaving || !form.isDirty || form.processing || v.method !== 'get') return;
    event.preventDefault();
    confirm({
        title: 'Leave without saving?',
        body: 'Your changes to this note will be lost.',
        confirmLabel: 'Discard changes',
        cancelLabel: 'Keep editing',
        tone: 'danger',
    }).then((ok) => {
        if (!ok) return;
        leaving = true;
        router.visit(v.url.toString());
    });
});
const onBeforeUnload = (e: BeforeUnloadEvent) => {
    if (form.isDirty && !form.processing) e.preventDefault();
};
const onKey = (e: KeyboardEvent) => {
    if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
        e.preventDefault();
        if (!form.processing) emit('submit', form);
    }
};
onMounted(() => {
    window.addEventListener('beforeunload', onBeforeUnload);
    window.addEventListener('keydown', onKey);
    nextTick(grow);
    if (!form.name) title.value?.focus();
});
onUnmounted(() => {
    stopBefore();
    window.removeEventListener('beforeunload', onBeforeUnload);
    window.removeEventListener('keydown', onKey);
});
</script>

<template>
    <form class="flex flex-col gap-5" @submit.prevent="emit('submit', form)">
        <!-- Action bar -->
        <div
            class="bg-canvas/85 sticky top-0 z-20 -mx-4 flex items-center gap-3 px-4 py-3 backdrop-blur sm:-mx-6 sm:px-6 lg:-mx-10 lg:px-10"
        >
            <Link
                :href="backHref"
                class="text-ink-muted hover:text-ink inline-flex items-center gap-1 rounded-pill py-2 pr-3 text-sm"
            >
                <ArrowLeft :size="18" aria-hidden="true" /> {{ backLabel }}
            </Link>
            <p class="text-ink-muted hidden text-sm sm:block">{{ heading }}</p>
            <div class="ml-auto flex items-center gap-3">
                <span
                    v-if="form.isDirty"
                    class="text-ink-muted hidden items-center gap-2 text-[13px] sm:inline-flex"
                    role="status"
                >
                    <span class="bg-accent-text size-1.5 rounded-pill" aria-hidden="true" /> Unsaved changes
                </span>
                <span class="text-ink-muted hidden font-mono text-[11px] md:inline">⌘↵</span>
                <Button type="submit" variant="primary" :loading="form.processing" :icon="Check">{{
                    submitLabel
                }}</Button>
            </div>
        </div>

        <div class="grid gap-5 lg:grid-cols-[minmax(0,1fr)_320px] lg:items-start">
            <!-- Writing canvas -->
            <section class="bg-card min-w-0 rounded-lg px-5 py-8 sm:px-12 sm:py-12">
                <label for="note-title" class="sr-only">Title</label>
                <textarea
                    id="note-title"
                    ref="title"
                    v-model="form.name"
                    rows="1"
                    maxlength="255"
                    placeholder="Untitled note"
                    class="text-display placeholder:text-ink-muted/50 w-full resize-none overflow-hidden bg-transparent outline-none"
                    :aria-invalid="!!form.errors.name"
                    aria-describedby="note-title-error"
                    @input="grow"
                    @keydown.enter.exact.prevent
                />
                <p v-if="form.errors.name" id="note-title-error" class="fz-field-error mt-2">{{ form.errors.name }}</p>

                <div class="fz-control mt-6 h-11 rounded-pill" :data-invalid="!!form.errors.link || undefined">
                    <Link2 :size="17" class="text-ink-muted shrink-0" aria-hidden="true" />
                    <label for="note-link" class="sr-only">Link</label>
                    <input
                        id="note-link"
                        v-model="form.link"
                        type="url"
                        placeholder="Paste a link (optional)"
                        class="min-w-0 flex-1 bg-transparent font-mono text-[13px] outline-none"
                    />
                    <a
                        v-if="form.link"
                        :href="form.link"
                        target="_blank"
                        rel="noopener"
                        class="text-ink-muted hover:text-ink"
                        aria-label="Open link"
                        ><ExternalLink :size="16"
                    /></a>
                </div>
                <p v-if="form.errors.link" class="fz-field-error mt-2">{{ form.errors.link }}</p>

                <div class="fz-note-editor mt-8">
                    <TiptapEditor v-model="form.description" placeholder="Start writing…" />
                </div>
                <p v-if="form.errors.description" class="fz-field-error mt-2">{{ form.errors.description }}</p>
            </section>

            <!-- Meta -->
            <aside class="flex flex-col gap-3 lg:sticky lg:top-20">
                <div class="bg-card flex flex-col gap-4 rounded-lg p-5">
                    <p class="section-title">Visibility</p>
                    <div class="fz-seg grid grid-cols-2" role="radiogroup" aria-label="Visibility">
                        <button
                            v-for="opt in [
                                { v: false, label: 'Private', icon: Lock },
                                { v: true, label: 'Public', icon: Globe },
                            ]"
                            :key="opt.label"
                            type="button"
                            role="radio"
                            :aria-checked="form.is_public === opt.v"
                            class="inline-flex items-center justify-center gap-2 rounded-pill py-2 text-[13px] font-medium"
                            :class="form.is_public === opt.v ? 'bg-ink text-card' : 'text-ink-muted'"
                            @click="form.is_public = opt.v"
                        >
                            <component :is="opt.icon" :size="15" aria-hidden="true" /> {{ opt.label }}
                        </button>
                    </div>
                    <p class="text-ink-muted text-[13px]">
                        {{
                            form.is_public
                                ? 'Anyone with the API can read it; links get summarized automatically.'
                                : 'Only you can see it.'
                        }}
                    </p>
                    <label class="flex cursor-pointer items-center justify-between gap-3">
                        <span class="inline-flex items-center gap-2 text-sm"
                            ><Star
                                :size="16"
                                :class="form.is_favorite ? 'text-accent-text fill-current' : 'text-ink-muted'"
                                aria-hidden="true"
                            />
                            Favorite</span
                        >
                        <input v-model="form.is_favorite" type="checkbox" role="switch" class="peer sr-only" />
                        <span class="fz-mini-switch" aria-hidden="true" />
                    </label>
                </div>

                <div class="bg-card flex flex-col gap-3 rounded-lg p-5">
                    <div class="flex items-center justify-between">
                        <p class="section-title">
                            Tags
                            <span v-if="form.tag_ids.length" class="text-ink-muted font-mono text-[12px]">{{
                                form.tag_ids.length
                            }}</span>
                        </p>
                        <Link :href="tagsRoute.index().url" class="text-ink-muted hover:text-ink text-[13px]"
                            >Manage</Link
                        >
                    </div>
                    <div v-if="allTags.length" class="flex flex-wrap gap-1.5">
                        <button
                            v-for="tag in allTags"
                            :key="tag.id"
                            type="button"
                            :aria-pressed="form.tag_ids.includes(tag.id)"
                            class="inline-flex h-8 items-center gap-2 rounded-pill px-3 text-[13px] transition-colors"
                            :class="
                                form.tag_ids.includes(tag.id)
                                    ? 'bg-ink text-card'
                                    : 'bg-sunken text-ink-muted hover:text-ink'
                            "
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
                    <p v-else class="text-ink-muted text-[13px]">No tags yet.</p>
                </div>

                <div v-if="files?.length" class="bg-card flex flex-col gap-2 rounded-lg p-5">
                    <p class="section-title mb-1">Attachments</p>
                    <a
                        v-for="file in files"
                        :key="file.id"
                        :href="file.presigned_url || undefined"
                        target="_blank"
                        rel="noopener"
                        class="hover:bg-control -mx-2 flex items-center gap-3 rounded-sm p-2"
                    >
                        <FileText :size="16" class="text-ink-muted shrink-0" aria-hidden="true" />
                        <span class="min-w-0 flex-1 truncate text-[13px]">{{ file.original_name }}</span>
                        <span class="text-ink-muted font-mono text-[11px]">{{ size(file.size) }}</span>
                    </a>
                </div>
            </aside>
        </div>
    </form>
</template>

<style>
.fz-mini-switch {
    position: relative;
    width: 42px;
    height: 26px;
    flex: none;
    border-radius: var(--radius-pill);
    background: var(--bg-control-hover);
    transition: background-color var(--duration-fast) var(--fz-ease-smooth);
}
.fz-mini-switch::after {
    content: '';
    position: absolute;
    top: 3px;
    left: 3px;
    width: 20px;
    height: 20px;
    border-radius: var(--radius-pill);
    background: var(--ink);
    transition: transform var(--duration-base) var(--fz-ease-spring);
}
.peer:checked + .fz-mini-switch {
    background: var(--accent);
}
.peer:checked + .fz-mini-switch::after {
    transform: translateX(16px);
    background: var(--ink-on-accent);
}
.peer:focus-visible + .fz-mini-switch {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
}
</style>

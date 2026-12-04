<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { CornerDownLeft, PenLine } from '@lucide/vue';
import { ref } from 'vue';
import { linkHost } from '@/lib/noteText';
import notesRoute from '@/routes/notes';

const value = ref('');
const busy = ref(false);
const input = ref<HTMLInputElement | null>(null);

defineExpose({ focus: () => input.value?.focus() });

const isUrl = (text: string) => /^https?:\/\/\S+$/i.test(text);

/** Title → a new note; a pasted URL → a link note named after its host. */
function create() {
    const text = value.value.trim();
    if (!text || busy.value) return;
    const payload = isUrl(text) ? { name: linkHost(text), link: text } : { name: text };
    busy.value = true;
    router.post(notesRoute.store().url, payload, {
        onSuccess: () => (value.value = ''),
        onFinish: () => (busy.value = false),
    });
}
</script>

<template>
    <form class="bg-raised shadow-pop flex h-14 items-center gap-3 rounded-pill pl-5 pr-2" @submit.prevent="create">
        <PenLine :size="18" class="text-accent-text shrink-0" aria-hidden="true" />
        <label for="note-composer" class="sr-only">Write a note</label>
        <input
            id="note-composer"
            ref="input"
            v-model="value"
            type="text"
            autocomplete="off"
            maxlength="2048"
            placeholder="Write a note, or paste a link"
            class="placeholder:text-ink-muted min-w-0 flex-1 bg-transparent text-[15px] outline-none"
            :disabled="busy"
            @keydown.esc="input?.blur()"
        />
        <button
            type="submit"
            class="inline-flex h-10 shrink-0 items-center gap-1.5 rounded-pill px-4 text-[13px] font-medium transition-[background-color,color,transform] duration-fast ease-spring active:scale-[0.96]"
            :class="value.trim() ? 'bg-accent text-ink-on-accent' : 'bg-control text-ink-muted'"
            :disabled="!value.trim() || busy"
        >
            <CornerDownLeft :size="15" aria-hidden="true" />
            Create
        </button>
    </form>
</template>

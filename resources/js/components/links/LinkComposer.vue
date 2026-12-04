<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import { CornerDownLeft, Link2, SlidersHorizontal } from '@lucide/vue';
import { ref } from 'vue';
import linksRoute from '@/routes/links';
import type { ShortLink } from '@/types/links';

const emit = defineEmits<{ more: [url: string]; created: [link: ShortLink] }>();

const page = usePage();
const value = ref('');
const busy = ref(false);
const error = ref<string | null>(null);
const input = ref<HTMLInputElement | null>(null);

defineExpose({ focus: () => input.value?.focus() });

/** Paste a long URL, press Enter: the link gets a random slug right away. */
function create() {
    const url = value.value.trim();
    if (!url || busy.value) return;
    busy.value = true;
    error.value = null;
    router.post(
        linksRoute.store().url,
        { destination_url: url },
        {
            preserveScroll: true,
            onSuccess: () => {
                value.value = '';
                const link = page.props.selected as ShortLink | null;
                if (link) emit('created', link);
            },
            onError: (errors) => (error.value = errors.destination_url ?? Object.values(errors)[0] ?? null),
            onFinish: () => (busy.value = false),
        },
    );
}
</script>

<template>
    <div>
        <form class="flex h-14 items-center gap-3 rounded-pill bg-raised pr-2 pl-5 shadow-pop" @submit.prevent="create">
            <Link2 :size="18" class="shrink-0 text-accent-text" aria-hidden="true" />
            <label for="link-composer" class="sr-only">Paste a long URL to shorten</label>
            <input
                id="link-composer"
                ref="input"
                v-model="value"
                type="url"
                inputmode="url"
                autocomplete="off"
                maxlength="2048"
                placeholder="Paste a long URL"
                class="min-w-0 flex-1 bg-transparent text-[15px] outline-none placeholder:text-ink-muted"
                :aria-invalid="!!error || undefined"
                aria-describedby="link-composer-error"
                @input="error = null"
            />
            <button
                type="button"
                class="inline-flex size-10 shrink-0 items-center justify-center rounded-pill text-ink-muted hover:bg-control hover:text-ink"
                aria-label="Shorten with a custom slug or expiry"
                title="Custom slug, title or expiry"
                @click="emit('more', value.trim())"
            >
                <SlidersHorizontal :size="17" />
            </button>
            <button
                type="submit"
                class="inline-flex h-10 shrink-0 items-center gap-2 rounded-pill bg-accent px-4 text-[13px] font-medium text-ink-on-accent transition-[background-color,transform] duration-fast ease-spring hover:bg-accent-hover active:scale-[0.96] disabled:opacity-50"
                :disabled="!value.trim() || busy"
            >
                Shorten <CornerDownLeft :size="14" aria-hidden="true" />
            </button>
        </form>
        <p v-if="error" id="link-composer-error" class="fz-field-error mt-2 px-5">
            {{ error }}
        </p>
    </div>
</template>

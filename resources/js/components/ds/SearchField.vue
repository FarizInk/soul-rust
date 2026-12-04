<script setup lang="ts">
import { Loader2, Search, X } from '@lucide/vue';
import { ref } from 'vue';

const props = withDefaults(
    defineProps<{ label: string; placeholder?: string; shortcut?: string; pending?: boolean }>(),
    { placeholder: 'Search', shortcut: undefined },
);
const model = defineModel<string>({ default: '' });
const input = ref<HTMLInputElement | null>(null);
const id = `search-${Math.random().toString(36).slice(2, 8)}`;

defineExpose({ focus: () => input.value?.focus() });
void props;
</script>

<template>
    <div class="fz-control h-12 rounded-pill">
        <label :for="id" class="sr-only">{{ label }}</label>
        <Loader2 v-if="pending" :size="18" class="text-ink-muted shrink-0 animate-spin" aria-hidden="true" />
        <Search v-else :size="18" class="text-ink-muted shrink-0" aria-hidden="true" />
        <input
            :id="id"
            ref="input"
            v-model="model"
            type="search"
            :placeholder="placeholder"
            autocomplete="off"
            class="min-w-0 flex-1 bg-transparent text-[15px] outline-none [&::-webkit-search-cancel-button]:hidden"
            @keydown.esc="model ? (model = '') : input?.blur()"
        />
        <button
            v-if="model"
            type="button"
            class="text-ink-muted hover:text-ink -mr-1 rounded-pill p-1.5"
            aria-label="Clear search"
            @click="((model = ''), input?.focus())"
        >
            <X :size="16" />
        </button>
        <kbd
            v-else-if="shortcut"
            class="bg-card text-ink-muted rounded-sm px-2 py-0.5 font-mono text-[11px]"
            aria-hidden="true"
            >{{ shortcut }}</kbd
        >
    </div>
</template>

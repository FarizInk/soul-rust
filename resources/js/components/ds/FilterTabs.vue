<script setup lang="ts" generic="T extends string">
defineProps<{
    options: Array<{ value: T; label: string; count?: number }>;
    label: string;
}>();
const model = defineModel<T>({ required: true });
</script>

<template>
    <div role="radiogroup" :aria-label="label" class="flex flex-wrap items-center gap-1.5">
        <button
            v-for="opt in options"
            :key="opt.value"
            type="button"
            role="radio"
            :aria-checked="model === opt.value"
            class="inline-flex h-9 items-center gap-2 rounded-pill px-4 text-[13px] font-medium transition-[background-color,color,transform] duration-fast ease-spring active:scale-[0.96]"
            :class="
                model === opt.value
                    ? 'bg-ink text-card'
                    : 'bg-control text-ink-muted hover:bg-control-hover hover:text-ink'
            "
            @click="model = opt.value"
        >
            {{ opt.label }}
            <span
                v-if="opt.count !== undefined"
                class="font-mono text-[11px] tabular-nums"
                :class="model === opt.value ? 'text-card/70' : 'text-ink-muted'"
                >{{ opt.count }}</span
            >
        </button>
    </div>
</template>

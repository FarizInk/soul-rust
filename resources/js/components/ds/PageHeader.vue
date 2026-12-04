<script setup lang="ts">
defineProps<{ title: string; subtitle?: string }>();
</script>

<template>
    <header class="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
        <div class="min-w-0">
            <h1 class="text-display text-balance">{{ title }}</h1>
            <p v-if="subtitle" class="text-ink-muted mt-2 max-w-[60ch] text-[15px]">{{ subtitle }}</p>
            <slot name="below" />
        </div>
        <div v-if="$slots.actions" class="flex flex-wrap items-center gap-2"><slot name="actions" /></div>
    </header>
</template>

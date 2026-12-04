<script setup lang="ts">
import type { Component } from 'vue';

defineProps<{ title: string; body?: string; icon?: Component }>();
</script>

<template>
    <div class="flex flex-col items-center justify-center gap-3 px-6 py-16 text-center">
        <span
            v-if="icon"
            class="bg-control text-accent-text mb-2 inline-flex size-14 items-center justify-center rounded-md"
        >
            <component :is="icon" :size="24" aria-hidden="true" />
        </span>
        <p class="text-title">{{ title }}</p>
        <p v-if="body" class="text-ink-muted max-w-[420px] text-sm">{{ body }}</p>
        <div v-if="$slots.default" class="mt-3 flex flex-wrap justify-center gap-2"><slot /></div>
    </div>
</template>

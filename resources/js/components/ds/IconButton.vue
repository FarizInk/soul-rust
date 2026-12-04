<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import type { Component } from 'vue';
import { computed } from 'vue';

const props = withDefaults(
    defineProps<{
        icon: Component;
        /** Accessible name; also shown as the native tooltip. */
        label: string;
        size?: 'sm' | 'md';
        variant?: 'control' | 'ghost';
        href?: string;
        /** Toggle state — rendered as aria-pressed and the accent fill. */
        pressed?: boolean;
        disabled?: boolean;
    }>(),
    { size: 'md', variant: 'ghost', pressed: undefined },
);

const classes = computed(() => [
    'inline-flex shrink-0 items-center justify-center rounded-pill transition-[background-color,color,transform] duration-fast ease-spring',
    'hover:-rotate-6 active:scale-90 disabled:pointer-events-none disabled:opacity-40',
    props.size === 'sm' ? 'size-9' : 'size-11',
    props.pressed
        ? 'bg-accent text-ink-on-accent'
        : props.variant === 'control'
          ? 'bg-control text-ink hover:bg-tile-violet hover:text-ink-on-dark'
          : 'text-ink-muted hover:bg-control hover:text-ink',
]);
</script>

<template>
    <Link v-if="href" :href="href" :class="classes" :aria-label="label" :title="label">
        <component :is="icon" :size="size === 'sm' ? 17 : 19" aria-hidden="true" />
    </Link>
    <button
        v-else
        type="button"
        :class="classes"
        :aria-label="label"
        :title="label"
        :aria-pressed="pressed"
        :disabled="disabled"
    >
        <component :is="icon" :size="size === 'sm' ? 17 : 19" aria-hidden="true" />
    </button>
</template>

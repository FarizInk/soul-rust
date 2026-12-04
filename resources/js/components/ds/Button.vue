<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { Loader2 } from '@lucide/vue';
import type { Component } from 'vue';
import { computed } from 'vue';

const props = withDefaults(
    defineProps<{
        variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
        size?: 'sm' | 'md';
        href?: string;
        type?: 'button' | 'submit';
        icon?: Component;
        iconRight?: Component;
        loading?: boolean;
        disabled?: boolean;
    }>(),
    { variant: 'secondary', size: 'md', type: 'button' },
);

const variants = {
    primary: 'bg-accent text-ink-on-accent hover:bg-accent-hover',
    secondary: 'bg-control text-ink hover:bg-control-hover',
    ghost: 'text-ink-muted hover:bg-control hover:text-ink',
    danger: 'bg-negative text-ink-on-accent hover:opacity-90',
} as const;

const classes = computed(() => [
    'group/btn inline-flex shrink-0 select-none items-center justify-center gap-2 whitespace-nowrap rounded-pill font-medium',
    'transition-[background-color,color,transform,opacity] duration-fast ease-spring active:scale-[0.96]',
    'disabled:pointer-events-none disabled:opacity-50',
    props.size === 'sm' ? 'h-9 px-4 text-[13px]' : 'h-11 px-6 text-sm',
    variants[props.variant],
]);
</script>

<template>
    <Link v-if="href" :href="href" :class="classes">
        <component :is="icon" v-if="icon" :size="size === 'sm' ? 16 : 18" aria-hidden="true" />
        <slot />
        <component :is="iconRight" v-if="iconRight" :size="16" class="fz-nudge" aria-hidden="true" />
    </Link>
    <button v-else :type="type" :class="classes" :disabled="disabled || loading" :aria-busy="loading || undefined">
        <Loader2 v-if="loading" :size="16" class="animate-spin" aria-hidden="true" />
        <component :is="icon" v-else-if="icon" :size="size === 'sm' ? 16 : 18" aria-hidden="true" />
        <slot />
        <component :is="iconRight" v-if="iconRight" :size="16" class="fz-nudge" aria-hidden="true" />
    </button>
</template>

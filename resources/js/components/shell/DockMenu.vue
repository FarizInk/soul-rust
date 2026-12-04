<script setup lang="ts">
import { DropdownMenuContent, DropdownMenuPortal, DropdownMenuRoot, DropdownMenuTrigger } from 'reka-ui';

withDefaults(defineProps<{ side?: 'top' | 'bottom'; align?: 'start' | 'center' | 'end'; label: string }>(), {
    side: 'top',
    align: 'center',
});
</script>

<template>
    <DropdownMenuRoot :modal="false">
        <DropdownMenuTrigger as-child :aria-label="label">
            <slot name="trigger" />
        </DropdownMenuTrigger>
        <DropdownMenuPortal>
            <DropdownMenuContent
                :side="side"
                :align="align"
                :side-offset="14"
                class="fz-menu bg-raised text-ink shadow-pop z-50 min-w-60 rounded-md p-1.5 outline-none"
            >
                <slot />
            </DropdownMenuContent>
        </DropdownMenuPortal>
    </DropdownMenuRoot>
</template>

<style>
.fz-menu {
    animation: fz-menu-in var(--duration-base) var(--fz-ease-soft);
}
.fz-menu[data-side='top'] {
    transform-origin: bottom center;
}
.fz-menu-item {
    display: flex;
    height: 2.5rem;
    width: 100%;
    cursor: pointer;
    align-items: center;
    gap: 0.75rem;
    border-radius: var(--radius-sm);
    padding: 0 0.75rem;
    font-size: 14px;
    color: var(--ink);
    outline: none;
    transition: background-color var(--duration-instant) var(--fz-ease-smooth);
}
.fz-menu-item[data-highlighted] {
    background: var(--bg-control);
}
.fz-menu-item svg {
    color: var(--ink-muted);
}
@keyframes fz-menu-in {
    from {
        opacity: 0;
        transform: translateY(6px) scale(0.98);
    }
}
@media (prefers-reduced-motion: reduce) {
    .fz-menu {
        animation: none;
    }
}
</style>

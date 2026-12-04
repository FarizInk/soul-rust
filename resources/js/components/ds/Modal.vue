<script setup lang="ts">
import { X } from '@lucide/vue';
import {
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogOverlay,
    DialogPortal,
    DialogRoot,
    DialogTitle,
} from 'reka-ui';

withDefaults(defineProps<{ title: string; description?: string; width?: string }>(), { width: '480px' });
const open = defineModel<boolean>('open', { required: true });
</script>

<template>
    <DialogRoot v-model:open="open">
        <DialogPortal>
            <DialogOverlay class="fz-overlay" />
            <!-- Desktop: centered card. Below md: bottom sheet. -->
            <DialogContent
                class="fz-modal-sheet bg-raised text-ink fixed inset-x-0 bottom-0 z-50 flex max-h-[92svh] flex-col gap-5 overflow-y-auto rounded-t-lg p-6 pb-[max(1.5rem,env(safe-area-inset-bottom))] outline-none md:inset-x-auto md:bottom-auto md:left-1/2 md:top-1/2 md:w-[min(var(--modal-w),calc(100%-2rem))] md:-translate-x-1/2 md:-translate-y-1/2 md:rounded-lg md:p-8"
                :style="{ '--modal-w': width }"
            >
                <div class="bg-control mx-auto -mt-2 h-1 w-10 shrink-0 rounded-pill md:hidden" aria-hidden="true" />
                <header class="pr-12">
                    <DialogTitle class="text-title">{{ title }}</DialogTitle>
                    <DialogDescription v-if="description" class="text-ink-muted mt-1 text-sm">{{
                        description
                    }}</DialogDescription>
                </header>
                <slot />
                <DialogClose
                    class="text-ink-muted hover:bg-control hover:text-ink absolute right-4 top-4 inline-flex size-10 items-center justify-center rounded-pill transition-colors md:right-5 md:top-5"
                    aria-label="Close"
                >
                    <X :size="18" />
                </DialogClose>
            </DialogContent>
        </DialogPortal>
    </DialogRoot>
</template>

<style>
/*
 * Desktop: the card grows from its own centre (fade + slight scale), the way a native dialog
 * opens, and shrinks back a little faster. Below md: a bottom sheet that slides up from the edge.
 * Keyframes use `transform` only: the centring lives in Tailwind's `translate` property, and the
 * two compose. Repeating `translate(-50%, -50%)` here would offset the card twice.
 */
.fz-modal-sheet {
    animation: fz-sheet-in var(--duration-slow) var(--fz-ease-soft);
}
.fz-modal-sheet[data-state='closed'] {
    animation: fz-sheet-out var(--duration-base) var(--fz-ease-exit) forwards;
}
@media (min-width: 768px) {
    .fz-modal-sheet {
        transform-origin: center;
        animation: fz-modal-in var(--duration-base) var(--fz-ease-soft);
    }
    .fz-modal-sheet[data-state='closed'] {
        animation: fz-modal-out var(--duration-fast) var(--fz-ease-exit) forwards;
    }
}
.fz-overlay[data-state='closed'] {
    animation: fz-overlay-out var(--duration-fast) var(--fz-ease-exit) forwards;
}
@keyframes fz-modal-in {
    from {
        opacity: 0;
        transform: scale(0.96);
    }
}
@keyframes fz-modal-out {
    to {
        opacity: 0;
        transform: scale(0.97);
    }
}
@keyframes fz-sheet-in {
    from {
        transform: translateY(100%);
    }
}
@keyframes fz-sheet-out {
    to {
        transform: translateY(100%);
    }
}
@keyframes fz-overlay-out {
    to {
        opacity: 0;
    }
}
@media (prefers-reduced-motion: reduce) {
    .fz-modal-sheet,
    .fz-overlay {
        animation: none !important;
    }
}
</style>

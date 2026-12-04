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
.fz-modal-sheet {
    animation: fz-sheet-up var(--duration-slow) var(--fz-ease-soft);
}
@media (min-width: 768px) {
    .fz-modal-sheet {
        animation: fz-modal-pop var(--duration-base) var(--fz-ease-soft);
    }
}
.fz-modal-sheet[data-state='closed'] {
    animation: fz-fade-out var(--duration-fast) var(--fz-ease-exit) forwards;
}
@keyframes fz-sheet-up {
    from {
        transform: translateY(40px);
        opacity: 0;
    }
}
@keyframes fz-modal-pop {
    from {
        transform: translate(-50%, calc(-50% + 8px)) scale(0.98);
        opacity: 0;
    }
}
@keyframes fz-fade-out {
    to {
        opacity: 0;
    }
}
@media (prefers-reduced-motion: reduce) {
    .fz-modal-sheet {
        animation: none !important;
    }
}
</style>

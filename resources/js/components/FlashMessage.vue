<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { CheckCircle, AlertCircle, X, Info } from '@lucide/vue';
import { computed, watch, ref } from 'vue';

interface FlashMessage {
    success?: string;
    error?: string;
    result?: string;
}

const page = usePage();
const show = ref(false);
const message = ref('');
const type = ref<'success' | 'error' | 'info'>('info');

const flash = computed(() => page.props.flash as FlashMessage | undefined);

watch(
    flash,
    (newFlash) => {
        if (newFlash?.success) {
            message.value = newFlash.success;
            type.value = 'success';
            showNotification();
        } else if (newFlash?.error) {
            message.value = newFlash.error;
            type.value = 'error';
            showNotification();
        } else if (newFlash?.result) {
            message.value = newFlash.result;
            type.value = 'success';
            showNotification();
        }
    },
    { immediate: true },
);

let hideTimer: ReturnType<typeof setTimeout> | null = null;
function showNotification() {
    show.value = true;
    if (hideTimer) clearTimeout(hideTimer);
    hideTimer = setTimeout(() => (show.value = false), 4000);
}

const iconMap = {
    success: CheckCircle,
    error: AlertCircle,
    info: Info,
};

const iconClasses = {
    success: 'text-live',
    error: 'text-negative',
    info: 'text-accent-text',
};
</script>

<template>
    <!-- Toast: top-center, announced to screen readers (errors assertively). -->
    <div
        class="pointer-events-none fixed inset-x-0 top-4 z-[60] flex justify-center px-4"
        :aria-live="type === 'error' ? 'assertive' : 'polite'"
        role="status"
    >
        <Transition
            enter-active-class="transition-[opacity,transform] duration-base ease-spring"
            enter-from-class="-translate-y-3 opacity-0"
            leave-active-class="transition-[opacity,transform] duration-fast ease-exit"
            leave-to-class="-translate-y-2 opacity-0"
        >
            <div
                v-if="show && message"
                class="bg-raised text-ink shadow-pop pointer-events-auto flex max-w-md items-center gap-3 rounded-pill py-2 pl-4 pr-2"
            >
                <component
                    :is="iconMap[type]"
                    :size="18"
                    class="shrink-0"
                    :class="iconClasses[type]"
                    aria-hidden="true"
                />
                <p class="text-sm font-medium">{{ message }}</p>
                <button
                    type="button"
                    class="text-ink-muted hover:bg-control hover:text-ink inline-flex size-8 shrink-0 items-center justify-center rounded-pill"
                    aria-label="Dismiss"
                    @click="show = false"
                >
                    <X :size="15" />
                </button>
            </div>
        </Transition>
    </div>
</template>

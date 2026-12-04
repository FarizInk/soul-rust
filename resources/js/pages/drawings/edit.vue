<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { onBeforeUnmount, onMounted, ref } from 'vue';
import CommandPalette from '@/components/CommandPalette.vue';
import ConfirmHost from '@/components/ds/ConfirmHost.vue';
import Dock from '@/components/shell/Dock.vue';
import { useCommandPalette } from '@/composables/useCommandPalette';
import { useTheme } from '@/composables/useTheme';

interface Drawing {
    id: string;
    title: string;
    data: Record<string, unknown> | null;
    is_public: boolean;
}

/**
 * The Excalidraw canvas (React, loaded only here) inside the app shell: the dock (desktop),
 * Ctrl+K and the topbar's search button reach every other page without a full reload.
 */
const props = defineProps<{ drawing: Drawing | null }>();
const { toggle } = useTheme();
const { open: openPalette } = useCommandPalette();

const host = ref<HTMLDivElement | null>(null);
const ready = ref(false);
const failed = ref(false);
let unmount: (() => void) | undefined;
let disposed = false;

onMounted(async () => {
    try {
        const { mountEditor } = await import('@/excalidraw/mountEditor');
        if (disposed || !host.value) return;
        unmount = mountEditor(host.value, {
            initialDrawing: props.drawing,
            onToggleTheme: toggle,
            onOpenPalette: openPalette,
        });
        ready.value = true;
    } catch {
        failed.value = true;
    }
});

onBeforeUnmount(() => {
    disposed = true;
    unmount?.();
});
</script>

<template>
    <Head :title="drawing?.title ?? 'New drawing'" />

    <div class="relative h-dvh w-full overflow-hidden">
        <!-- React owns this element; Vue never renders children into it. -->
        <div ref="host" class="size-full" />
        <div v-if="!ready && !failed" class="absolute inset-x-0 top-0" role="status" aria-label="Loading editor">
            <div class="fz-skeleton h-12 w-full rounded-none" />
        </div>
        <p v-if="failed" class="text-negative absolute inset-x-0 top-1/3 text-center text-sm" role="alert">
            The editor didn't load. Refresh the page to try again.
        </p>

        <!-- Excalidraw keeps its own toolbar at the bottom on small screens. -->
        <div class="hidden lg:block"><Dock /></div>
        <CommandPalette />
        <ConfirmHost />
    </div>
</template>

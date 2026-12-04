<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ChevronLeft } from '@lucide/vue';
import { computed } from 'vue';
import CommandPalette from '@/components/CommandPalette.vue';
import ConfirmHost from '@/components/ds/ConfirmHost.vue';
import Dock from '@/components/shell/Dock.vue';
import PageSkeleton from '@/components/shell/PageSkeleton.vue';
import { navigationSkeleton } from '@/lib/navigationSkeleton';
import type { BreadcrumbItem } from '@/types';

/**
 * App shell (Fariz DS): flat canvas, floating chrome.
 * No sidebar, no top bar — navigation lives in the floating dock; each page
 * owns its header. `width="wide"` gives full-bleed workspaces (the notebook).
 */
const props = withDefaults(
    defineProps<{
        breadcrumbs?: BreadcrumbItem[];
        width?: 'default' | 'wide';
        /** Legacy: tags/show used a right rail; rendered inline now. */
        showMetaPanel?: boolean;
        metaPanelTitle?: string;
    }>(),
    { breadcrumbs: () => [], width: 'default', showMetaPanel: false, metaPanelTitle: 'Details' },
);

/** Pages deeper than one level get a compact way back to their parent. */
const parent = computed(() => (props.breadcrumbs.length > 1 ? props.breadcrumbs[props.breadcrumbs.length - 2] : null));

/** A slow page visit swaps this page for a skeleton; v-show keeps its state if the visit fails. */
const { visible: loadingPage } = navigationSkeleton;
</script>

<template>
    <div class="min-h-svh">
        <main
            class="mx-auto w-full px-4 pb-32 pt-5 sm:px-6 lg:px-10 lg:pt-8"
            :class="width === 'wide' ? 'max-w-[1440px]' : 'max-w-[1120px]'"
        >
            <PageSkeleton v-if="loadingPage" />
            <div v-show="!loadingPage">
                <Link
                    v-if="parent?.href"
                    :href="parent.href"
                    class="text-ink-muted hover:text-ink mb-4 inline-flex items-center gap-1 rounded-pill py-1 pr-3 text-sm transition-colors"
                >
                    <ChevronLeft :size="16" aria-hidden="true" />
                    {{ parent.title }}
                </Link>

                <slot />

                <section
                    v-if="showMetaPanel && $slots.metaPanel"
                    class="bg-card mt-6 rounded-lg p-6"
                    :aria-label="metaPanelTitle"
                >
                    <h2 class="section-title mb-3">{{ metaPanelTitle }}</h2>
                    <slot name="metaPanel" />
                </section>
            </div>
        </main>

        <Dock />
        <CommandPalette />
        <ConfirmHost />
    </div>
</template>

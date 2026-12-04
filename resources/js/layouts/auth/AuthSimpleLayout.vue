<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { Ghost } from '@lucide/vue';
import { home } from '@/routes';

defineProps<{ title?: string; description?: string }>();
</script>

<template>
    <div class="bg-canvas grid min-h-svh lg:grid-cols-[minmax(0,1fr)_minmax(0,560px)]">
        <!-- Brand panel -->
        <aside
            class="bg-tile-void text-ink-on-dark relative m-3 hidden flex-col justify-between overflow-hidden rounded-lg p-10 lg:flex"
            aria-hidden="true"
        >
            <Link :href="home()" class="fz-dock-logo !size-12" tabindex="-1"><Ghost :size="22" /></Link>
            <div class="relative z-10">
                <p class="text-display-xl max-w-[12ch]">One place for notes, money and files.</p>
                <p class="text-ink-on-dark-muted mt-4 max-w-sm text-[15px]">
                    Soul is your personal hub. Sign in to pick up where you left off.
                </p>
            </div>
            <!-- Orbit mark: a planet with a tilted lime ring, after fariz.dev's accretion logo -->
            <svg
                class="pointer-events-none absolute -right-16 top-10 w-[460px] max-w-[70%]"
                viewBox="0 0 460 460"
                fill="none"
            >
                <g transform="rotate(-22 230 230)">
                    <path
                        d="M40 230a190 62 0 0 1 380 0"
                        stroke="var(--tile-lime)"
                        stroke-width="18"
                        stroke-linecap="round"
                    />
                </g>
                <circle cx="230" cy="230" r="118" fill="var(--tile-violet)" />
                <circle cx="230" cy="230" r="70" fill="var(--tile-deep)" />
                <g transform="rotate(-22 230 230)">
                    <path
                        d="M420 230a190 62 0 0 1-380 0"
                        stroke="var(--tile-lime)"
                        stroke-width="18"
                        stroke-linecap="round"
                    />
                </g>
            </svg>
        </aside>

        <!-- Form -->
        <main class="flex flex-col justify-center px-6 py-12 sm:px-12">
            <div class="mx-auto w-full max-w-[400px]">
                <Link :href="home()" class="fz-dock-logo mb-10 lg:hidden" aria-label="Soul home"
                    ><Ghost :size="20"
                /></Link>
                <h1 class="text-display">{{ title }}</h1>
                <p v-if="description" class="text-ink-muted mt-2 text-[15px]">{{ description }}</p>
                <div class="mt-8"><slot /></div>
            </div>
        </main>
    </div>
</template>

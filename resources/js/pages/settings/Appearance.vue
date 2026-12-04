<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { Monitor, Moon, Sun } from '@lucide/vue';
import PerformanceModeToggle from '@/components/PerformanceModeToggle.vue';
import { useTheme } from '@/composables/useTheme';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import SettingsLayout from '@/layouts/settings/Layout.vue';
import { edit } from '@/routes/appearance';
import { type BreadcrumbItem } from '@/types';

const breadcrumbItems: BreadcrumbItem[] = [
    {
        title: 'Appearance settings',
        href: edit().url,
    },
];

const { mode, setMode } = useTheme();

const options = [
    { value: 'dark' as const, label: 'Dark', icon: Moon, desc: 'Blackhole canvas, the default' },
    { value: 'light' as const, label: 'Light', icon: Sun, desc: 'Lavender canvas, dark ink' },
    { value: 'system' as const, label: 'Auto', icon: Monitor, desc: 'Follows your device setting' },
];
</script>

<template>
    <FluidAppLayout :breadcrumbs="breadcrumbItems">
        <Head title="Appearance settings" />

        <SettingsLayout>
            <section class="bg-card rounded-lg p-6 sm:p-8" aria-labelledby="theme-title">
                <h2 id="theme-title" class="text-title">Theme</h2>
                <p class="text-ink-muted mt-1 text-sm">Saved on this device. Auto follows your system setting.</p>

                <div class="mt-6 grid gap-3 sm:grid-cols-3" role="radiogroup" aria-labelledby="theme-title">
                    <button
                        v-for="opt in options"
                        :key="opt.value"
                        type="button"
                        role="radio"
                        :aria-checked="mode === opt.value"
                        class="group flex flex-col gap-3 rounded-md p-2 text-left transition-colors"
                        :class="
                            mode === opt.value ? 'bg-accent text-ink-on-accent' : 'bg-control hover:bg-control-hover'
                        "
                        @click="setMode(opt.value)"
                    >
                        <!-- Live preview rendered with the real tokens of that theme -->
                        <span class="relative block h-24 overflow-hidden rounded-sm" aria-hidden="true">
                            <span
                                v-for="(t, i) in opt.value === 'system' ? ['dark', 'light'] : [opt.value]"
                                :key="t"
                                :data-theme="t"
                                class="bg-canvas absolute inset-y-0 flex flex-col gap-1.5 p-2.5"
                                :class="
                                    opt.value === 'system' ? (i === 0 ? 'left-0 w-1/2' : 'right-0 w-1/2') : 'inset-x-0'
                                "
                            >
                                <span class="bg-card block h-3 w-3/4 rounded-pill" />
                                <span class="bg-card block flex-1 rounded-sm" />
                                <span class="bg-accent block h-3 w-1/3 rounded-pill" />
                            </span>
                        </span>
                        <span class="flex items-center gap-2 px-1 pb-1 text-sm font-medium">
                            <component :is="opt.icon" :size="16" aria-hidden="true" /> {{ opt.label }}
                        </span>
                    </button>
                </div>
            </section>

            <section class="bg-card rounded-lg p-6 sm:p-8">
                <PerformanceModeToggle />
            </section>
        </SettingsLayout>
    </FluidAppLayout>
</template>

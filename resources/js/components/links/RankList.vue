<script setup lang="ts">
import { computed } from 'vue';
import type { RankedItem } from '@/types/links';

const props = defineProps<{
    title: string;
    items: RankedItem[];
    format?: (label: string) => string;
}>();

const max = computed(() => Math.max(1, ...props.items.map((i) => i.count)));
const total = computed(() => props.items.reduce((n, i) => n + i.count, 0));
</script>

<template>
    <section class="rounded-lg bg-card p-5" :aria-label="title">
        <h3 class="section-title">{{ title }}</h3>
        <ol v-if="items.length" class="mt-4 flex flex-col gap-2.5">
            <li
                v-for="item in items"
                :key="item.label"
                class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1"
            >
                <span class="truncate text-[13px]" :title="format ? format(item.label) : item.label">{{
                    format ? format(item.label) : item.label
                }}</span>
                <span class="font-mono text-[12px] text-ink-muted tabular-nums">
                    {{ item.count }}<span class="ml-1.5 opacity-70">{{ Math.round((item.count / total) * 100) }}%</span>
                </span>
                <span class="relative col-span-2 h-1.5 overflow-hidden rounded-pill bg-sunken" role="presentation">
                    <span
                        class="absolute inset-y-0 left-0 rounded-pill bg-tile-violet transition-[width] duration-slow ease-soft"
                        :style="{ width: `${(item.count / max) * 100}%` }"
                    />
                </span>
            </li>
        </ol>
        <p v-else class="mt-4 text-[13px] text-ink-muted">No clicks in this range.</p>
    </section>
</template>

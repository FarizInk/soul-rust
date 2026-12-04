<script setup lang="ts">
import { computed } from 'vue';
import Switch from '@/components/ui/switch/Switch.vue';
import { usePerformanceMode } from '@/composables/usePerformanceMode';

const { performanceMode, updatePerformanceMode } = usePerformanceMode();

const isFancy = computed(() => performanceMode.value === 'fancy');

const toggle = (value: boolean) => {
    updatePerformanceMode(value ? 'fancy' : 'performance');
};
</script>

<template>
    <div class="flex items-center justify-between gap-4">
        <div class="space-y-1">
            <p class="text-title">Performance mode</p>
            <p class="text-ink-muted text-sm">
                Reduce animations and blur effects for lower CPU usage. Recommended for Firefox.
            </p>
        </div>
        <Switch :model-value="isFancy" @update:model-value="toggle" />
    </div>
</template>

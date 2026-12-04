import type { ComputedRef, Ref } from 'vue';
import { computed, onMounted, ref } from 'vue';

export type PerformanceMode = 'performance' | 'fancy';

export type UsePerformanceModeReturn = {
    performanceMode: Ref<PerformanceMode>;
    isPerformanceMode: ComputedRef<boolean>;
    isFancyMode: ComputedRef<boolean>;
    updatePerformanceMode: (value: PerformanceMode) => void;
};

const STORAGE_KEY = 'performance-mode';

const performanceMode = ref<PerformanceMode>('performance');

function applyPerformanceClass(mode: PerformanceMode): void {
    if (typeof document === 'undefined') {
        return;
    }

    document.documentElement.classList.toggle('perf-mode', mode === 'performance');
}

export function initializePerformanceMode(): void {
    if (typeof window === 'undefined') {
        return;
    }

    const stored = localStorage.getItem(STORAGE_KEY) as PerformanceMode | null;
    const mode = stored || 'performance';
    performanceMode.value = mode;
    applyPerformanceClass(mode);
}

export function usePerformanceMode(): UsePerformanceModeReturn {
    onMounted(() => {
        const stored = localStorage.getItem(STORAGE_KEY) as PerformanceMode | null;
        if (stored) {
            performanceMode.value = stored;
        }
        applyPerformanceClass(performanceMode.value);
    });

    const isPerformanceMode = computed(() => performanceMode.value === 'performance');
    const isFancyMode = computed(() => performanceMode.value === 'fancy');

    function updatePerformanceMode(value: PerformanceMode) {
        performanceMode.value = value;
        localStorage.setItem(STORAGE_KEY, value);
        applyPerformanceClass(value);
    }

    return {
        performanceMode,
        isPerformanceMode,
        isFancyMode,
        updatePerformanceMode,
    };
}

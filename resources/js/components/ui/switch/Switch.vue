<script setup lang="ts">
import { computed } from 'vue';

const props = defineProps<{
    modelValue?: boolean;
    disabled?: boolean;
}>();

const emit = defineEmits<{
    'update:modelValue': [value: boolean];
}>();

const switched = computed(() => props.modelValue ?? false);

const toggle = () => {
    emit('update:modelValue', !switched.value);
};
</script>

<template>
    <button
        type="button"
        role="switch"
        :aria-checked="switched"
        :disabled="disabled"
        @click="toggle"
        :class="[
            'peer inline-flex h-7 w-[46px] shrink-0 cursor-pointer items-center rounded-pill p-[3px] transition-colors duration-fast disabled:cursor-not-allowed disabled:opacity-50',
            switched ? 'bg-accent' : 'bg-control-hover',
        ]"
    >
        <span
            :class="[
                'block size-[22px] rounded-pill transition-transform duration-base ease-spring',
                switched ? 'translate-x-[18px] bg-ink-on-accent' : 'translate-x-0 bg-ink',
            ]"
        />
    </button>
</template>

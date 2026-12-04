<script setup lang="ts">
import type { DialogRootEmits, DialogRootProps } from 'reka-ui';
import { watch } from 'vue';
import { DialogRoot, useForwardPropsEmits } from 'reka-ui';
import { lockScroll, unlockScroll } from '@/composables/useScrollLock';

const props = defineProps<DialogRootProps>();
const emits = defineEmits<DialogRootEmits>();

const forwarded = useForwardPropsEmits(props, emits);

watch(
    () => props.open,
    (open) => {
        if (open) lockScroll();
        else unlockScroll();
    },
);
</script>

<template>
    <DialogRoot v-slot="slotProps" data-slot="dialog" v-bind="forwarded">
        <slot v-bind="slotProps" />
    </DialogRoot>
</template>

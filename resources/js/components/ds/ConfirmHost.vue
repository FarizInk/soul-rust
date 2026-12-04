<script setup lang="ts">
import { computed } from 'vue';
import { confirmState } from '@/composables/useConfirm';
import Button from './Button.vue';
import Modal from './Modal.vue';

const open = computed({
    get: () => confirmState.open,
    set: (v: boolean) => {
        if (!v) confirmState.settle(false);
    },
});
</script>

<template>
    <Modal
        v-if="confirmState.options"
        v-model:open="open"
        :title="confirmState.options.title"
        :description="confirmState.options.body"
        width="440px"
    >
        <div class="flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
            <Button variant="ghost" @click="confirmState.settle(false)">{{
                confirmState.options.cancelLabel ?? 'Cancel'
            }}</Button>
            <Button
                :variant="confirmState.options.tone === 'danger' ? 'danger' : 'primary'"
                @click="confirmState.settle(true)"
            >
                {{ confirmState.options.confirmLabel ?? 'Confirm' }}
            </Button>
        </div>
    </Modal>
</template>

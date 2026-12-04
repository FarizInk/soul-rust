<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { ArrowDownRight, ArrowUpRight, Trash2 } from '@lucide/vue';
import { computed, nextTick, ref, watch } from 'vue';
import Button from '@/components/ds/Button.vue';
import Modal from '@/components/ds/Modal.vue';
import { useConfirm } from '@/composables/useConfirm';
import { formatIDR, parseAmount } from '@/lib/money';
import { resolveTagColor } from '@/lib/tagColor';
import financeRoute from '@/routes/finance';
import type { Transaction } from '@/types/finance';
import type { NoteTag } from '@/types/notes';

const props = defineProps<{ transaction: Transaction | null; allTags: NoteTag[] }>();
const open = defineModel<boolean>('open', { required: true });
const confirm = useConfirm();

const today = () => new Date().toLocaleDateString('en-CA');
const form = useForm({
    type: 'expense' as 'income' | 'expense',
    amount: 0,
    description: '',
    transaction_date: today(),
    tag_ids: [] as string[],
});
const amountText = ref('');
const amountInput = ref<HTMLInputElement | null>(null);

watch(
    open,
    (isOpen) => {
        if (!isOpen) return;
        const t = props.transaction;
        form.clearErrors();
        form.defaults({
            type: t?.type ?? 'expense',
            amount: t?.amount ?? 0,
            description: t?.description ?? '',
            transaction_date: t?.transaction_date?.slice(0, 10) ?? today(),
            tag_ids: t?.tags.map((x) => x.id) ?? [],
        });
        form.reset();
        amountText.value = t ? new Intl.NumberFormat('id-ID').format(t.amount) : '';
        nextTick(() => amountInput.value?.focus());
    },
    { immediate: true },
);

/** Keep the field readable ("1.500.000") while storing an integer. */
function onAmount(e: Event) {
    const n = parseAmount((e.target as HTMLInputElement).value);
    form.amount = n;
    amountText.value = n ? new Intl.NumberFormat('id-ID').format(n) : '';
}

const toggleTag = (id: string) => {
    const i = form.tag_ids.indexOf(id);
    if (i > -1) form.tag_ids.splice(i, 1);
    else form.tag_ids.push(id);
};

const isEdit = computed(() => !!props.transaction);
function submit() {
    const opts = {
        preserveScroll: true,
        preserveState: true,
        viewTransition: true,
        onSuccess: () => (open.value = false),
    };
    if (props.transaction) form.put(financeRoute.update(props.transaction.id).url, opts);
    else form.post(financeRoute.store().url, opts);
}

async function destroy() {
    if (!props.transaction) return;
    const ok = await confirm({
        title: 'Delete this transaction?',
        body: `${formatIDR(props.transaction.amount)} · ${props.transaction.description || 'No description'}`,
        confirmLabel: 'Delete transaction',
        tone: 'danger',
    });
    if (ok) {
        open.value = false;
        router.delete(financeRoute.destroy(props.transaction.id).url, { preserveScroll: true, viewTransition: true });
    }
}
</script>

<template>
    <Modal v-model:open="open" :title="isEdit ? 'Edit transaction' : 'Add transaction'">
        <form class="flex flex-col gap-5" @submit.prevent="submit">
            <div class="fz-seg grid grid-cols-2" role="radiogroup" aria-label="Type">
                <button
                    v-for="opt in [
                        { v: 'expense', label: 'Money out', icon: ArrowDownRight },
                        { v: 'income', label: 'Money in', icon: ArrowUpRight },
                    ] as const"
                    :key="opt.v"
                    type="button"
                    role="radio"
                    :aria-checked="form.type === opt.v"
                    class="inline-flex items-center justify-center gap-2 rounded-pill py-2.5 text-sm font-medium transition-colors"
                    :class="
                        form.type === opt.v
                            ? opt.v === 'income'
                                ? 'bg-tile-lilac text-ink-on-bright'
                                : 'bg-tile-deep text-ink-on-dark'
                            : 'text-ink-muted'
                    "
                    @click="form.type = opt.v"
                >
                    <component :is="opt.icon" :size="16" aria-hidden="true" /> {{ opt.label }}
                </button>
            </div>

            <div class="fz-field">
                <label for="tx-amount" class="fz-field-label">Amount</label>
                <div class="fz-control h-16 rounded-md" :data-invalid="!!form.errors.amount || undefined">
                    <span class="text-ink-muted font-mono text-lg">Rp</span>
                    <input
                        id="tx-amount"
                        ref="amountInput"
                        :value="amountText"
                        inputmode="numeric"
                        autocomplete="off"
                        placeholder="0"
                        class="min-w-0 flex-1 bg-transparent font-mono text-[28px] tabular-nums outline-none"
                        :class="form.type === 'income' ? 'text-live' : 'text-ink'"
                        @input="onAmount"
                    />
                </div>
                <p v-if="form.errors.amount" class="fz-field-error">{{ form.errors.amount }}</p>
            </div>

            <div class="grid gap-4 sm:grid-cols-[minmax(0,1fr)_170px]">
                <div class="fz-field">
                    <label for="tx-desc" class="fz-field-label">What was it for?</label>
                    <div class="fz-control">
                        <input
                            id="tx-desc"
                            v-model="form.description"
                            maxlength="1000"
                            class="min-w-0 flex-1 bg-transparent outline-none"
                            placeholder="Groceries, salary…"
                        />
                    </div>
                </div>
                <div class="fz-field">
                    <label for="tx-date" class="fz-field-label">Date</label>
                    <div class="fz-control" :data-invalid="!!form.errors.transaction_date || undefined">
                        <input
                            id="tx-date"
                            v-model="form.transaction_date"
                            type="date"
                            class="min-w-0 flex-1 bg-transparent font-mono text-[13px] outline-none [color-scheme:inherit]"
                        />
                    </div>
                </div>
            </div>

            <fieldset v-if="allTags.length" class="fz-field">
                <legend class="fz-field-label mb-2">Tags</legend>
                <div class="flex flex-wrap gap-1.5">
                    <button
                        v-for="tag in allTags"
                        :key="tag.id"
                        type="button"
                        :aria-pressed="form.tag_ids.includes(tag.id)"
                        class="inline-flex h-8 items-center gap-2 rounded-pill px-3 text-[13px] transition-colors"
                        :class="
                            form.tag_ids.includes(tag.id)
                                ? 'bg-ink text-card'
                                : 'bg-sunken text-ink-muted hover:text-ink'
                        "
                        @click="toggleTag(tag.id)"
                    >
                        <span
                            class="size-2 rounded-pill"
                            :style="{ background: resolveTagColor(tag.color) }"
                            aria-hidden="true"
                        />
                        {{ tag.name }}
                    </button>
                </div>
            </fieldset>

            <div class="flex flex-col-reverse gap-3 sm:flex-row sm:items-center">
                <Button v-if="isEdit" variant="ghost" :icon="Trash2" class="!text-negative sm:mr-auto" @click="destroy"
                    >Delete</Button
                >
                <Button variant="ghost" class="sm:ml-auto" :class="{ 'sm:ml-0': isEdit }" @click="open = false"
                    >Cancel</Button
                >
                <Button type="submit" variant="primary" :loading="form.processing" :disabled="form.amount < 1">{{
                    isEdit ? 'Save' : 'Add transaction'
                }}</Button>
            </div>
        </form>
    </Modal>
</template>

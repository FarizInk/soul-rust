<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import { Check, Copy, KeyRound, Plus, ShieldOff } from '@lucide/vue';
import { computed, ref, watch } from 'vue';
import Button from '@/components/ds/Button.vue';
import EmptyState from '@/components/ds/EmptyState.vue';
import Modal from '@/components/ds/Modal.vue';
import PageHeader from '@/components/ds/PageHeader.vue';
import { useConfirm } from '@/composables/useConfirm';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';

interface ApiKey {
    id: string;
    name: string;
    key_prefix: string;
    last_used_at: string | null;
    revoked_at: string | null;
    created_at: string;
}

const props = defineProps<{ apiKeys: ApiKey[] }>();
const page = usePage();
const confirm = useConfirm();

const active = computed(() => props.apiKeys.filter((k) => !k.revoked_at));
const revoked = computed(() => props.apiKeys.filter((k) => k.revoked_at));
const showRevoked = ref(false);

// ---- Create → reveal once ----
const open = ref(false);
const form = useForm({ name: '' });
const newKey = computed(
    () => (page.props.flash as { newKey?: { id: string; name: string; key: string } } | undefined)?.newKey,
);
const origin = typeof window !== 'undefined' ? window.location.origin : '';
const revealed = ref<{ name: string; key: string } | null>(null);
watch(
    newKey,
    (k) => {
        if (k) {
            revealed.value = k;
            open.value = true;
        }
    },
    { immediate: true },
);
watch(open, (o) => {
    if (o && !revealed.value) form.reset();
    if (!o) revealed.value = null;
});
const create = () => form.post('/api-keys', { preserveScroll: true });

const copied = ref(false);
async function copy(text: string) {
    await navigator.clipboard.writeText(text);
    copied.value = true;
    setTimeout(() => (copied.value = false), 1600);
}

async function revoke(k: ApiKey) {
    const ok = await confirm({
        title: `Revoke "${k.name}"?`,
        body: 'Apps using this key stop working right away. You cannot undo this.',
        confirmLabel: 'Revoke key',
        tone: 'danger',
    });
    if (ok) router.delete(`/api-keys/${k.id}`, { preserveScroll: true, viewTransition: true });
}

// The controller sends display strings: last_used_at as "2 hours ago", created_at as "26 Oct 2026".
const used = (d: string | null) => (d ? `used ${d}` : 'never used');
const date = (d: string) => {
    const parsed = new Date(d);
    return isNaN(parsed.getTime())
        ? d
        : parsed.toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });
};
</script>

<template>
    <Head title="API Keys" />

    <FluidAppLayout>
        <PageHeader
            title="API keys"
            subtitle="Keys let your other apps, like fariz.dev, read and write Soul data. Send one as a Bearer token."
        >
            <template #actions>
                <Button variant="primary" :icon="Plus" @click="open = true">New key</Button>
            </template>
        </PageHeader>

        <section class="mt-8" aria-label="Active keys">
            <ul v-if="active.length" class="flex flex-col gap-2">
                <li
                    v-for="k in active"
                    :key="k.id"
                    class="bg-card flex flex-wrap items-center gap-x-4 gap-y-2 rounded-lg p-3 sm:p-4"
                    :style="{ 'view-transition-name': `key-${k.id}`, 'view-transition-class': 'note-card' }"
                >
                    <span
                        class="bg-tile-lilac text-ink-on-bright inline-flex size-11 shrink-0 items-center justify-center rounded-md"
                        aria-hidden="true"
                        ><KeyRound :size="18"
                    /></span>
                    <span class="min-w-0 flex-1">
                        <span class="block truncate text-[15px] font-medium">{{ k.name }}</span>
                        <span class="text-ink-muted mt-0.5 block font-mono text-[12px]"
                            >{{ k.key_prefix }} · created {{ date(k.created_at) }} · {{ used(k.last_used_at) }}</span
                        >
                    </span>
                    <span class="text-live inline-flex items-center gap-2 text-[13px]"
                        ><span class="bg-live size-2 rounded-pill" aria-hidden="true" /> Active</span
                    >
                    <Button size="sm" variant="ghost" :icon="ShieldOff" @click="revoke(k)">Revoke</Button>
                </li>
            </ul>
            <EmptyState
                v-else
                :icon="KeyRound"
                title="No active keys"
                body="Create a key for each app that talks to Soul, so you can revoke one without breaking the others."
            >
                <Button variant="primary" size="sm" :icon="Plus" @click="open = true">New key</Button>
            </EmptyState>
        </section>

        <section v-if="revoked.length" class="mt-8" aria-label="Revoked keys">
            <button
                type="button"
                class="text-ink-muted hover:text-ink text-[13px] font-medium"
                :aria-expanded="showRevoked"
                @click="showRevoked = !showRevoked"
            >
                {{ showRevoked ? 'Hide' : 'Show' }} {{ revoked.length }} revoked
                {{ revoked.length === 1 ? 'key' : 'keys' }}
            </button>
            <ul v-if="showRevoked" class="mt-3 flex flex-col gap-1">
                <li
                    v-for="k in revoked"
                    :key="k.id"
                    class="text-ink-muted flex items-center gap-3 rounded-md px-4 py-3 text-[13px]"
                >
                    <ShieldOff :size="15" aria-hidden="true" />
                    <span class="min-w-0 flex-1 truncate line-through">{{ k.name }}</span>
                    <span class="font-mono text-[12px]">{{ k.key_prefix }} · revoked {{ date(k.revoked_at!) }}</span>
                </li>
            </ul>
        </section>

        <Modal
            v-model:open="open"
            :title="revealed ? 'Copy your new key' : 'New API key'"
            :description="
                revealed
                    ? 'This is the only time it is shown. Store it somewhere safe.'
                    : 'Name it after the app that will use it.'
            "
        >
            <div v-if="revealed" class="flex flex-col gap-4">
                <div class="bg-tile-lime text-ink-on-bright rounded-md p-4">
                    <p class="text-[13px] font-medium">{{ revealed.name }}</p>
                    <p class="mt-2 break-all font-mono text-[14px]">{{ revealed.key }}</p>
                </div>
                <div class="bg-sunken text-ink-muted overflow-x-auto rounded-md p-4 font-mono text-[12px]">
                    curl -H "Authorization: Bearer {{ revealed.key.slice(0, 12) }}…" {{ origin }}/api/notes
                </div>
                <div class="flex justify-end gap-3">
                    <Button
                        :icon="copied ? Check : Copy"
                        :class="copied ? '!bg-live !text-ink-on-bright' : ''"
                        aria-live="polite"
                        @click="copy(revealed.key)"
                        >{{ copied ? 'Copied' : 'Copy key' }}</Button
                    >
                    <Button variant="primary" @click="open = false">Done</Button>
                </div>
            </div>
            <form v-else class="flex flex-col gap-5" @submit.prevent="create">
                <div class="fz-field">
                    <label for="key-name" class="fz-field-label">Name</label>
                    <div class="fz-control" :data-invalid="!!form.errors.name || undefined">
                        <input
                            id="key-name"
                            v-model="form.name"
                            required
                            maxlength="255"
                            autocomplete="off"
                            placeholder="fariz.dev portfolio"
                            class="min-w-0 flex-1 bg-transparent outline-none"
                        />
                    </div>
                    <p v-if="form.errors.name" class="fz-field-error">{{ form.errors.name }}</p>
                </div>
                <div class="flex justify-end gap-3">
                    <Button variant="ghost" @click="open = false">Cancel</Button>
                    <Button type="submit" variant="primary" :loading="form.processing" :disabled="!form.name.trim()"
                        >Create key</Button
                    >
                </div>
            </form>
        </Modal>
    </FluidAppLayout>
</template>

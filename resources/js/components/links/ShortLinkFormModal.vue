<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';
import Button from '@/components/ds/Button.vue';
import Modal from '@/components/ds/Modal.vue';
import linksRoute from '@/routes/links';
import type { ShortLink } from '@/types/links';

const props = defineProps<{
    link: ShortLink | null;
    shortBase: string;
    initialUrl?: string;
}>();
const open = defineModel<boolean>('open', { required: true });

const form = useForm({
    destination_url: '',
    slug: '',
    title: '',
    expires_at: '',
});

/** ISO timestamp → value for <input type="datetime-local"> in the viewer's timezone. */
function toLocalInput(iso: string | null): string {
    if (!iso) return '';
    const d = new Date(iso);
    const pad = (n: number) => String(n).padStart(2, '0');
    return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

watch(
    open,
    (isOpen) => {
        if (!isOpen) return;
        form.clearErrors();
        form.defaults({
            destination_url: props.link?.destination_url ?? props.initialUrl ?? '',
            slug: props.link?.slug ?? '',
            title: props.link?.title ?? '',
            expires_at: toLocalInput(props.link?.expires_at ?? null),
        });
        form.reset();
    },
    { immediate: true },
);

const isEdit = computed(() => !!props.link);
const shortBaseLabel = computed(() => props.shortBase.replace(/^https?:\/\//, '') + '/');
const slugChanged = computed(() => isEdit.value && form.slug.trim().toLowerCase() !== props.link?.slug);

function submit() {
    form.transform((data) => ({
        destination_url: data.destination_url.trim(),
        slug: data.slug.trim().toLowerCase() || (isEdit.value ? undefined : null),
        title: data.title.trim() || null,
        expires_at: data.expires_at ? new Date(data.expires_at).toISOString() : null,
    }));
    const opts = {
        preserveScroll: true,
        onSuccess: () => (open.value = false),
    };
    if (props.link) form.put(linksRoute.update(props.link.id).url, opts);
    else form.post(linksRoute.store().url, opts);
}
</script>

<template>
    <Modal
        v-model:open="open"
        :title="isEdit ? 'Edit short link' : 'New short link'"
        :description="
            isEdit ? `${link?.clicks_count ?? 0} clicks so far.` : 'Leave the slug empty to get a random one.'
        "
        width="520px"
    >
        <form class="flex flex-col gap-5" @submit.prevent="submit">
            <div class="fz-field">
                <label for="link-destination" class="fz-field-label">Destination</label>
                <div class="fz-control" :data-invalid="!!form.errors.destination_url || undefined">
                    <input
                        id="link-destination"
                        v-model="form.destination_url"
                        type="url"
                        inputmode="url"
                        required
                        maxlength="2048"
                        autocomplete="off"
                        placeholder="https://"
                        class="min-w-0 flex-1 bg-transparent outline-none"
                    />
                </div>
                <p v-if="form.errors.destination_url" class="fz-field-error">
                    {{ form.errors.destination_url }}
                </p>
            </div>

            <div class="fz-field">
                <label for="link-slug" class="fz-field-label"
                    >Slug <span class="fz-field-opt">letters, numbers and dashes</span></label
                >
                <div class="fz-control" :data-invalid="!!form.errors.slug || undefined">
                    <span class="shrink-0 font-mono text-[13px] text-ink-muted" aria-hidden="true">{{
                        shortBaseLabel
                    }}</span>
                    <input
                        id="link-slug"
                        v-model="form.slug"
                        maxlength="64"
                        autocomplete="off"
                        spellcheck="false"
                        pattern="[A-Za-z0-9\-]{1,64}"
                        :required="isEdit"
                        :placeholder="isEdit ? '' : 'random'"
                        class="min-w-0 flex-1 bg-transparent font-mono text-[13px] lowercase outline-none"
                    />
                </div>
                <p v-if="form.errors.slug" class="fz-field-error">
                    {{ form.errors.slug }}
                </p>
                <p v-else-if="slugChanged" class="mt-1.5 text-[12px] text-ink-muted">
                    The old address /s/{{ link?.slug }} will stop working.
                </p>
            </div>

            <div class="fz-field">
                <label for="link-title" class="fz-field-label"
                    >Title <span class="fz-field-opt">only you see it</span></label
                >
                <div class="fz-control" :data-invalid="!!form.errors.title || undefined">
                    <input
                        id="link-title"
                        v-model="form.title"
                        maxlength="255"
                        autocomplete="off"
                        placeholder="CV for recruiters"
                        class="min-w-0 flex-1 bg-transparent outline-none"
                    />
                </div>
                <p v-if="form.errors.title" class="fz-field-error">
                    {{ form.errors.title }}
                </p>
            </div>

            <div class="fz-field">
                <label for="link-expires" class="fz-field-label"
                    >Expires <span class="fz-field-opt">optional</span></label
                >
                <div class="fz-control" :data-invalid="!!form.errors.expires_at || undefined">
                    <input
                        id="link-expires"
                        v-model="form.expires_at"
                        type="datetime-local"
                        class="min-w-0 flex-1 bg-transparent outline-none"
                    />
                    <button
                        v-if="form.expires_at"
                        type="button"
                        class="shrink-0 text-[13px] text-ink-muted hover:text-ink"
                        @click="form.expires_at = ''"
                    >
                        Clear
                    </button>
                </div>
                <p v-if="form.errors.expires_at" class="fz-field-error">
                    {{ form.errors.expires_at }}
                </p>
            </div>

            <div class="flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
                <Button variant="ghost" @click="open = false">Cancel</Button>
                <Button
                    type="submit"
                    variant="primary"
                    :loading="form.processing"
                    :disabled="!form.destination_url.trim()"
                >
                    {{ isEdit ? 'Save link' : 'Create link' }}
                </Button>
            </div>
        </form>
    </Modal>
</template>

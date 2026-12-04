<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { Check, Hash } from '@lucide/vue';
import { computed, watch } from 'vue';
import Button from '@/components/ds/Button.vue';
import Modal from '@/components/ds/Modal.vue';
import { resolveTagColor, slugifyTag, TAG_COLOR_PRESETS } from '@/lib/tagColor';
import tagsRoute from '@/routes/tags';

export interface ManagedTag {
    id: string;
    tag: string;
    name: string;
    color: string | null;
    notes_count: number;
}

const props = defineProps<{ tag: ManagedTag | null }>();
const open = defineModel<boolean>('open', { required: true });

const form = useForm({ name: '', tag: '', color: TAG_COLOR_PRESETS[0] as string });
let slugTouched = false;

watch(
    open,
    (isOpen) => {
        if (!isOpen) return;
        form.clearErrors();
        form.defaults({
            name: props.tag?.name ?? '',
            tag: props.tag?.tag ?? '',
            color: props.tag?.color ?? TAG_COLOR_PRESETS[0],
        });
        form.reset();
        slugTouched = !!props.tag;
    },
    { immediate: true },
);

watch(
    () => form.name,
    (name) => {
        if (!slugTouched) form.tag = slugifyTag(name);
    },
);

const validHex = computed(() => /^#[0-9a-f]{6}$/i.test(form.color));
const isEdit = computed(() => !!props.tag);

function submit() {
    const opts = { preserveScroll: true, onSuccess: () => (open.value = false) };
    if (props.tag) form.put(tagsRoute.update(props.tag.tag).url, opts);
    else form.post(tagsRoute.store().url, opts);
}
</script>

<template>
    <Modal
        v-model:open="open"
        :title="isEdit ? 'Edit tag' : 'New tag'"
        :description="isEdit ? `Used on ${tag?.notes_count} notes.` : 'Tags group notes by topic or status.'"
    >
        <form class="flex flex-col gap-5" @submit.prevent="submit">
            <!-- Live preview -->
            <div class="bg-sunken flex items-center justify-center rounded-md py-6">
                <span class="bg-card inline-flex h-10 items-center gap-2.5 rounded-pill px-4 text-[15px] font-medium">
                    <span
                        class="size-3 rounded-pill"
                        :style="{ background: resolveTagColor(validHex ? form.color : null) }"
                        aria-hidden="true"
                    />
                    {{ form.name || 'Tag name' }}
                </span>
            </div>

            <div class="fz-field">
                <label for="tag-name" class="fz-field-label">Name</label>
                <div class="fz-control" :data-invalid="!!form.errors.name || undefined">
                    <input
                        id="tag-name"
                        v-model="form.name"
                        required
                        maxlength="255"
                        autocomplete="off"
                        class="min-w-0 flex-1 bg-transparent outline-none"
                        placeholder="In review"
                    />
                </div>
                <p v-if="form.errors.name" class="fz-field-error">{{ form.errors.name }}</p>
            </div>

            <div class="fz-field">
                <label for="tag-slug" class="fz-field-label"
                    >Slug <span class="fz-field-opt">used in links</span></label
                >
                <div class="fz-control" :data-invalid="!!form.errors.tag || undefined">
                    <Hash :size="16" class="text-ink-muted shrink-0" aria-hidden="true" />
                    <input
                        id="tag-slug"
                        v-model="form.tag"
                        required
                        maxlength="50"
                        autocomplete="off"
                        class="min-w-0 flex-1 bg-transparent font-mono text-[13px] outline-none"
                        @input="slugTouched = true"
                    />
                </div>
                <p v-if="form.errors.tag" class="fz-field-error">{{ form.errors.tag }}</p>
            </div>

            <fieldset class="fz-field">
                <legend class="fz-field-label mb-2">Color</legend>
                <div class="flex flex-wrap items-center gap-2">
                    <button
                        v-for="c in TAG_COLOR_PRESETS"
                        :key="c"
                        type="button"
                        class="inline-flex size-9 items-center justify-center rounded-pill transition-transform duration-fast ease-spring hover:-rotate-6 active:scale-90"
                        :style="{ background: c }"
                        :aria-label="`Color ${c}`"
                        :aria-pressed="form.color.toLowerCase() === c"
                        @click="form.color = c"
                    >
                        <Check
                            v-if="form.color.toLowerCase() === c"
                            :size="16"
                            class="text-ink-on-bright"
                            aria-hidden="true"
                        />
                    </button>
                    <label
                        class="fz-control ml-1 h-9 min-h-0 w-[120px] rounded-pill px-3"
                        :data-invalid="!validHex || undefined"
                    >
                        <span class="sr-only">Custom color</span>
                        <input
                            v-model="form.color"
                            maxlength="7"
                            class="w-full bg-transparent font-mono text-[13px] uppercase outline-none"
                            spellcheck="false"
                        />
                    </label>
                </div>
                <p v-if="form.errors.color" class="fz-field-error">{{ form.errors.color }}</p>
            </fieldset>

            <div class="flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
                <Button variant="ghost" @click="open = false">Cancel</Button>
                <Button
                    type="submit"
                    variant="primary"
                    :loading="form.processing"
                    :disabled="!validHex || !form.name || !form.tag"
                >
                    {{ isEdit ? 'Save tag' : 'Create tag' }}
                </Button>
            </div>
        </form>
    </Modal>
</template>

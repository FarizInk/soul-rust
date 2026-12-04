<script setup lang="ts">
import { Head, router } from '@inertiajs/vue3';
import { Check, Copy, ExternalLink, File as FileIcon, Link2, Upload, X } from '@lucide/vue';
import axios from 'axios';
import { computed, ref } from 'vue';
import Button from '@/components/ds/Button.vue';
import EmptyState from '@/components/ds/EmptyState.vue';
import PageHeader from '@/components/ds/PageHeader.vue';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import tempUploadApi from '@/routes/api/temp-upload';

interface TempFile {
    id: string;
    data: {
        files: Array<{
            id: string;
            original_name: string;
            size: number;
            mime_type: string;
        }>;
        expires_at: string;
    };
    created_at: string;
}

interface Shortlink {
    id: string;
    shortlink_code: string;
    file_ids: string[];
    shortlink_url: string;
    created_at: string;
    expires_at: string;
}

interface Props {
    recentUploads: TempFile[];
    recentShortlinks: Shortlink[];
}

const props = defineProps<Props>();

// ---- Picking & uploading ----
const picked = ref<File[]>([]);
const dragging = ref(false);
const uploading = ref(false);
const error = ref('');
const input = ref<HTMLInputElement | null>(null);

const addFiles = (list: FileList | null) => {
    if (!list) return;
    picked.value = [...picked.value, ...Array.from(list)];
    error.value = '';
};
const onDrop = (e: DragEvent) => {
    dragging.value = false;
    addFiles(e.dataTransfer?.files ?? null);
};
const removePicked = (i: number) => picked.value.splice(i, 1);

async function upload() {
    if (!picked.value.length) return;
    uploading.value = true;
    error.value = '';
    const body = new FormData();
    picked.value.forEach((f) => body.append('files[]', f));
    try {
        const { data } = await axios.post(tempUploadApi.upload().url, body, {
            headers: { Accept: 'application/json' },
        });
        if (!data.success) throw new Error(data.error?.message);
        picked.value = [];
        if (input.value) input.value.value = '';
        router.reload({ only: ['recentUploads', 'recentShortlinks'] });
    } catch (e) {
        const msg = axios.isAxiosError(e)
            ? (e.response?.data?.error?.message ?? e.response?.data?.message)
            : (e as Error).message;
        error.value = msg || 'The upload failed. Check your connection and try again.';
    } finally {
        uploading.value = false;
    }
}

// ---- Files & sharing ----
const files = computed(() =>
    props.recentUploads
        .flatMap((u) =>
            (u.data.files ?? []).map((f) => ({
                id: f.id,
                name: f.original_name,
                size: f.size,
                mime: f.mime_type,
                expires: u.data.expires_at,
            })),
        )
        .slice(0, 30),
);
const selected = ref<string[]>([]);
const toggle = (id: string) => {
    const i = selected.value.indexOf(id);
    if (i > -1) selected.value.splice(i, 1);
    else selected.value.push(id);
};

const sharing = ref(false);
const freshCode = ref<string | null>(null);
async function share() {
    sharing.value = true;
    try {
        const { data } = await axios.post(
            tempUploadApi.shortlink.create().url,
            { file_ids: selected.value },
            { headers: { Accept: 'application/json' } },
        );
        freshCode.value = data.data?.shortlink_code ?? null;
        selected.value = [];
        if (data.data?.shortlink_url) copy(data.data.shortlink_url);
        router.reload({ only: ['recentShortlinks'] });
    } catch {
        error.value = 'The share link could not be created. Try again.';
    } finally {
        sharing.value = false;
    }
}

const copiedUrl = ref<string | null>(null);
async function copy(url: string) {
    await navigator.clipboard.writeText(url);
    copiedUrl.value = url;
    setTimeout(() => (copiedUrl.value = null), 1600);
}

const size = (b: number) =>
    b < 1024 ? `${b} B` : b < 1048576 ? `${(b / 1024).toFixed(1)} KB` : `${(b / 1048576).toFixed(1)} MB`;
const left = (d: string) => {
    const ms = new Date(d).getTime() - Date.now();
    if (ms <= 0) return 'expired';
    const h = Math.floor(ms / 3600000);
    return h >= 1 ? `${h}h left` : `${Math.max(1, Math.floor(ms / 60000))}m left`;
};
const expired = (d: string) => new Date(d).getTime() <= Date.now();
</script>

<template>
    <Head title="Temp upload" />

    <FluidAppLayout>
        <PageHeader
            title="Temp upload"
            subtitle="Files you drop here are kept for 24 hours. Pick some to share them with a single link."
        />

        <!-- Drop zone -->
        <section
            class="mt-8 flex flex-col items-center justify-center gap-4 rounded-lg px-6 py-12 text-center transition-colors duration-fast"
            :class="dragging ? 'bg-tile-violet text-ink-on-dark' : 'bg-card'"
            @dragover.prevent="dragging = true"
            @dragleave.prevent="dragging = false"
            @drop.prevent="onDrop"
        >
            <span
                class="bg-accent text-ink-on-accent inline-flex size-14 items-center justify-center rounded-pill"
                aria-hidden="true"
                ><Upload :size="24"
            /></span>
            <div>
                <p class="text-title">{{ dragging ? 'Drop to add them' : 'Drop files here' }}</p>
                <p class="text-sm" :class="dragging ? 'text-ink-on-dark' : 'text-ink-muted'">or</p>
            </div>
            <label
                class="bg-control hover:bg-control-hover text-ink inline-flex h-11 cursor-pointer items-center rounded-pill px-6 text-sm font-medium focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-[var(--focus-ring)]"
            >
                Choose files
                <input
                    ref="input"
                    type="file"
                    multiple
                    class="sr-only"
                    @change="addFiles(($event.target as HTMLInputElement).files)"
                />
            </label>

            <ul v-if="picked.length" class="mt-2 flex w-full max-w-md flex-col gap-1 text-left">
                <li
                    v-for="(f, i) in picked"
                    :key="`${f.name}-${i}`"
                    class="bg-sunken flex items-center gap-3 rounded-md py-2 pl-3 pr-1 text-sm"
                >
                    <FileIcon :size="16" class="text-ink-muted shrink-0" aria-hidden="true" />
                    <span class="min-w-0 flex-1 truncate">{{ f.name }}</span>
                    <span class="text-ink-muted font-mono text-[11px]">{{ size(f.size) }}</span>
                    <button
                        type="button"
                        class="text-ink-muted hover:text-ink inline-flex size-8 items-center justify-center rounded-pill"
                        :aria-label="`Remove ${f.name}`"
                        @click="removePicked(i)"
                    >
                        <X :size="15" />
                    </button>
                </li>
            </ul>
            <Button v-if="picked.length" variant="primary" :icon="Upload" :loading="uploading" @click="upload"
                >Upload {{ picked.length }} {{ picked.length === 1 ? 'file' : 'files' }}</Button
            >
            <p v-if="error" class="fz-field-error" role="alert">{{ error }}</p>
        </section>

        <div class="mt-10 grid gap-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,380px)]">
            <!-- Files -->
            <section aria-labelledby="files-title">
                <h2 id="files-title" class="section-title mb-3">
                    Your files <span class="text-ink-muted font-mono text-[12px]">{{ files.length }}</span>
                </h2>
                <ul v-if="files.length" class="bg-card flex flex-col rounded-lg p-1.5">
                    <li v-for="f in files" :key="f.id">
                        <label
                            class="hover:bg-control flex cursor-pointer items-center gap-3 rounded-md p-3 transition-colors"
                            :class="{ 'opacity-50': expired(f.expires) }"
                        >
                            <input
                                type="checkbox"
                                class="peer sr-only"
                                :checked="selected.includes(f.id)"
                                :disabled="expired(f.expires)"
                                @change="toggle(f.id)"
                            />
                            <span
                                class="inline-flex size-6 shrink-0 items-center justify-center rounded-[7px] transition-colors peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--focus-ring)]"
                                :class="selected.includes(f.id) ? 'bg-accent text-ink-on-accent' : 'bg-control'"
                                aria-hidden="true"
                            >
                                <Check v-if="selected.includes(f.id)" :size="15" />
                            </span>
                            <span class="min-w-0 flex-1">
                                <span class="block truncate text-sm">{{ f.name }}</span>
                                <span class="text-ink-muted font-mono text-[11px]">{{ size(f.size) }}</span>
                            </span>
                            <span
                                class="font-mono text-[12px]"
                                :class="expired(f.expires) ? 'text-negative' : 'text-ink-muted'"
                                >{{ left(f.expires) }}</span
                            >
                        </label>
                    </li>
                </ul>
                <EmptyState
                    v-else
                    :icon="Upload"
                    title="No files yet"
                    body="Uploaded files show up here until they expire."
                />
            </section>

            <!-- Share links -->
            <section aria-labelledby="links-title">
                <h2 id="links-title" class="section-title mb-3">Share links</h2>
                <ul v-if="recentShortlinks.length" class="flex flex-col gap-2">
                    <li
                        v-for="l in recentShortlinks"
                        :key="l.id"
                        class="flex flex-col gap-3 rounded-lg p-4"
                        :class="l.shortlink_code === freshCode ? 'bg-tile-lime text-ink-on-bright' : 'bg-card'"
                    >
                        <div class="flex items-center gap-3">
                            <Link2 :size="17" class="shrink-0" aria-hidden="true" />
                            <span class="min-w-0 flex-1 truncate font-mono text-[14px]"
                                >/files/{{ l.shortlink_code }}</span
                            >
                            <span
                                class="font-mono text-[11px]"
                                :class="l.shortlink_code === freshCode ? '' : 'text-ink-muted'"
                                >{{ l.file_ids.length }} {{ l.file_ids.length === 1 ? 'file' : 'files' }} ·
                                {{ left(l.expires_at) }}</span
                            >
                        </div>
                        <div class="flex gap-2">
                            <button
                                type="button"
                                class="inline-flex h-9 flex-1 items-center justify-center gap-2 rounded-pill text-[13px] font-medium transition-colors"
                                :class="
                                    copiedUrl === l.shortlink_url
                                        ? 'bg-live text-ink-on-bright'
                                        : l.shortlink_code === freshCode
                                          ? 'bg-ink-on-bright text-tile-lime'
                                          : 'bg-control hover:bg-control-hover'
                                "
                                @click="copy(l.shortlink_url)"
                            >
                                <Check v-if="copiedUrl === l.shortlink_url" :size="15" /><Copy v-else :size="15" />
                                {{ copiedUrl === l.shortlink_url ? 'Copied' : 'Copy link' }}
                            </button>
                            <a
                                :href="l.shortlink_url"
                                target="_blank"
                                rel="noopener"
                                class="inline-flex size-9 items-center justify-center rounded-pill"
                                :class="
                                    l.shortlink_code === freshCode
                                        ? 'bg-ink-on-bright text-tile-lime'
                                        : 'bg-control hover:bg-control-hover'
                                "
                                aria-label="Open share page"
                                ><ExternalLink :size="15"
                            /></a>
                        </div>
                    </li>
                </ul>
                <p v-else class="text-ink-muted bg-card rounded-lg p-5 text-sm">
                    Select files on the left to create a link anyone can open.
                </p>
            </section>
        </div>

        <!-- Selection bar -->
        <Transition
            enter-active-class="transition-[opacity,transform] duration-base ease-spring"
            enter-from-class="translate-y-4 opacity-0"
            leave-active-class="transition-[opacity,transform] duration-fast ease-exit"
            leave-to-class="translate-y-3 opacity-0"
        >
            <div
                v-if="selected.length"
                class="pointer-events-none fixed inset-x-0 bottom-24 z-30 flex justify-center px-4"
            >
                <div
                    class="bg-raised shadow-pop pointer-events-auto flex items-center gap-3 rounded-pill py-2 pl-5 pr-2"
                >
                    <span class="text-sm font-medium">{{ selected.length }} selected</span>
                    <button type="button" class="text-ink-muted hover:text-ink text-[13px]" @click="selected = []">
                        Clear
                    </button>
                    <Button variant="primary" size="sm" :icon="Link2" :loading="sharing" @click="share"
                        >Create share link</Button
                    >
                </div>
            </div>
        </Transition>
    </FluidAppLayout>
</template>

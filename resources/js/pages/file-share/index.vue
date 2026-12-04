<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { Download, FileText, Ghost, Image, Music, Paperclip, TimerOff, Video } from '@lucide/vue';
import { computed } from 'vue';
import Button from '@/components/ds/Button.vue';

interface SharedFile {
    id: string;
    original_name: string;
    mime_type: string;
    size: number;
    presigned_url: string | null;
}

const props = defineProps<{ shortlinkCode: string; files: SharedFile[]; expiresAt: string | null }>();

const expired = computed(() => !!props.expiresAt && new Date(props.expiresAt) < new Date());
const totalSize = computed(() => props.files.reduce((n, f) => n + f.size, 0));
const size = (b: number) =>
    b < 1024 ? `${b} B` : b < 1048576 ? `${(b / 1024).toFixed(1)} KB` : `${(b / 1048576).toFixed(1)} MB`;
const until = computed(() =>
    props.expiresAt
        ? new Date(props.expiresAt).toLocaleString('en-GB', {
              weekday: 'short',
              day: 'numeric',
              month: 'short',
              hour: '2-digit',
              minute: '2-digit',
          })
        : null,
);
const icon = (m: string) =>
    m.startsWith('image/')
        ? Image
        : m.startsWith('video/')
          ? Video
          : m.startsWith('audio/')
            ? Music
            : m.includes('pdf')
              ? FileText
              : Paperclip;

const download = (f: SharedFile) => f.presigned_url && window.open(f.presigned_url, '_blank', 'noopener');
const downloadAll = () => props.files.forEach((f, i) => setTimeout(() => download(f), i * 500));
</script>

<template>
    <Head :title="expired ? 'Link expired' : `${files.length} shared ${files.length === 1 ? 'file' : 'files'}`" />

    <div class="bg-canvas min-h-svh px-4 py-8 sm:py-16">
        <div class="mx-auto flex max-w-[640px] flex-col gap-6">
            <header class="flex items-center gap-3">
                <span class="fz-dock-logo !size-10" aria-hidden="true"><Ghost :size="18" /></span>
                <span class="text-[15px] font-medium">Soul</span>
                <span class="text-ink-muted ml-auto font-mono text-[12px]">/files/{{ shortlinkCode }}</span>
            </header>

            <section
                v-if="expired || !files.length"
                class="bg-card flex flex-col items-center gap-3 rounded-lg px-6 py-16 text-center"
            >
                <span
                    class="bg-control text-accent-text inline-flex size-14 items-center justify-center rounded-md"
                    aria-hidden="true"
                    ><TimerOff :size="24"
                /></span>
                <h1 class="text-display">This link has expired</h1>
                <p class="text-ink-muted max-w-sm text-[15px]">
                    Shared files are kept for 24 hours. Ask the person who sent it for a new link.
                </p>
            </section>

            <template v-else>
                <section class="bg-tile-void text-ink-on-dark rounded-lg p-6 sm:p-8">
                    <p class="text-ink-on-dark-muted text-[13px]">Shared with you</p>
                    <h1 class="text-display mt-2">{{ files.length }} {{ files.length === 1 ? 'file' : 'files' }}</h1>
                    <p class="text-ink-on-dark-muted mt-2 font-mono text-[12px]">
                        {{ size(totalSize) }}<template v-if="until"> · available until {{ until }}</template>
                    </p>
                    <Button v-if="files.length > 1" variant="primary" :icon="Download" class="mt-6" @click="downloadAll"
                        >Download all</Button
                    >
                </section>

                <ul class="bg-card flex flex-col rounded-lg p-1.5">
                    <li v-for="f in files" :key="f.id">
                        <button
                            type="button"
                            class="hover:bg-control flex w-full items-center gap-4 rounded-md p-3 text-left transition-colors disabled:opacity-50"
                            :disabled="!f.presigned_url"
                            @click="download(f)"
                        >
                            <span
                                class="bg-control inline-flex size-11 shrink-0 items-center justify-center rounded-md"
                                aria-hidden="true"
                                ><component :is="icon(f.mime_type)" :size="18"
                            /></span>
                            <span class="min-w-0 flex-1">
                                <span class="block truncate text-[15px]">{{ f.original_name }}</span>
                                <span class="text-ink-muted font-mono text-[12px]">{{ size(f.size) }}</span>
                            </span>
                            <Download :size="18" class="text-ink-muted shrink-0" aria-hidden="true" />
                            <span class="sr-only">Download {{ f.original_name }}</span>
                        </button>
                    </li>
                </ul>
            </template>
        </div>
    </div>
</template>

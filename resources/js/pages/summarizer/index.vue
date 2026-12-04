<script setup lang="ts">
import { Head, router, useForm } from '@inertiajs/vue3';
import { ArrowRight, BookmarkPlus, Check, Copy, ExternalLink, Sparkles } from '@lucide/vue';
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import Button from '@/components/ds/Button.vue';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import { linkHost } from '@/lib/noteText';
import notesRoute from '@/routes/notes';
import summarizer from '@/routes/summarizer';

/** A background summary; the page polls it until it is done or failed. */
interface Run {
    id: string;
    status: 'pending' | 'done' | 'failed';
    summary: string | null;
    content_length: number | null;
    url: string;
    error: string | null;
}

const props = defineProps<{ run: Run | null }>();

const POLL_MS = 3000;
// The job gives up after 30 minutes; past that the worker is probably not running.
const GIVE_UP_MS = 35 * 60 * 1000;

const form = useForm({ url: '' });
const run = ref<Run | null>(props.run);
const result = computed(() => (run.value?.status === 'done' ? run.value : null));
const failure = computed(() => (run.value?.status === 'failed' ? run.value.error : null));
const reading = computed(() => form.processing || run.value?.status === 'pending');

let timer: ReturnType<typeof setTimeout> | undefined;
let startedAt = Date.now();

async function poll() {
    const current = run.value;
    if (!current || current.status !== 'pending') return;
    try {
        const res = await fetch(summarizer.run.url(current.id), {
            headers: { Accept: 'application/json', 'X-Requested-With': 'XMLHttpRequest' },
            credentials: 'same-origin',
        });
        if (run.value?.id !== current.id) return;
        if (res.status === 404) {
            run.value = { ...current, status: 'failed', error: 'This summary expired. Try again.' };
            return;
        }
        if (res.ok) run.value = { ...(await res.json()), id: current.id };
    } catch {
        // A dropped request is retried on the next tick.
    }
    schedule();
}

function schedule() {
    clearTimeout(timer);
    if (run.value?.status !== 'pending') return;
    if (Date.now() - startedAt > GIVE_UP_MS) {
        run.value = { ...run.value, status: 'failed', error: 'This is taking too long. Try again later.' };
        return;
    }
    timer = setTimeout(poll, POLL_MS);
}

watch(
    () => props.run,
    (next) => {
        run.value = next;
        startedAt = Date.now();
        schedule();
    },
);
onMounted(schedule);
onUnmounted(() => clearTimeout(timer));

const summarize = () => {
    if (!form.url.trim()) return;
    form.post(summarizer.summarize().url, { preserveScroll: true, onSuccess: () => form.reset() });
};

const copied = ref(false);
async function copy() {
    if (!result.value?.summary) return;
    await navigator.clipboard.writeText(result.value.summary);
    copied.value = true;
    setTimeout(() => (copied.value = false), 1600);
}

/** Keep the summary: a private link note with the summary as its body. */
const saving = ref(false);
function saveAsNote() {
    const r = result.value;
    if (!r?.url || !r.summary) return;
    saving.value = true;
    const body = r.summary
        .split(/\n{2,}/)
        .map((p) => `<p>${p.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/\n/g, '<br>')}</p>`)
        .join('');
    router.post(
        notesRoute.store().url,
        { name: linkHost(r.url), link: r.url, description: body },
        { onFinish: () => (saving.value = false) },
    );
}
</script>

<template>
    <Head title="Summarizer" />

    <FluidAppLayout>
        <div class="mx-auto max-w-[760px]">
            <section class="flex flex-col items-center pt-6 text-center sm:pt-14">
                <span
                    class="bg-tile-violet text-ink-on-dark inline-flex size-14 items-center justify-center rounded-md"
                    aria-hidden="true"
                    ><Sparkles :size="24"
                /></span>
                <h1 class="text-display mt-6 text-balance">Summarize a link</h1>
                <p class="text-ink-muted mt-3 max-w-md text-[15px]">
                    Paste an article or page. Soul reads it and gives you the short version.
                </p>
            </section>

            <form
                class="bg-raised shadow-pop mt-10 flex h-16 items-center gap-2 rounded-pill pl-6 pr-2"
                @submit.prevent="summarize"
            >
                <label for="sum-url" class="sr-only">Link to summarize</label>
                <input
                    id="sum-url"
                    v-model="form.url"
                    type="url"
                    required
                    autofocus
                    placeholder="https://"
                    class="placeholder:text-ink-muted min-w-0 flex-1 bg-transparent font-mono text-[15px] outline-none"
                    :aria-invalid="!!form.errors.url"
                    aria-describedby="sum-error"
                />
                <Button
                    type="submit"
                    variant="primary"
                    :icon-right="ArrowRight"
                    :loading="reading"
                    :disabled="!form.url.trim()"
                    >Summarize</Button
                >
            </form>
            <p v-if="form.errors.url" id="sum-error" class="fz-field-error mt-3 justify-center">
                {{ form.errors.url }}
            </p>
            <p v-else-if="failure && !reading" class="fz-field-error mt-3 justify-center" role="alert">
                {{ failure }}
            </p>

            <!-- Reading -->
            <section
                v-if="reading"
                class="bg-card mt-8 flex flex-col gap-3 rounded-lg p-8"
                role="status"
                aria-label="Reading the page"
            >
                <p class="text-ink-muted inline-flex items-center gap-2 text-sm">
                    <span
                        class="bg-live size-2 rounded-pill shadow-[0_0_0_4px_color-mix(in_oklab,var(--live)_25%,transparent)]"
                        aria-hidden="true"
                    />
                    Reading the page…
                </p>
                <span
                    v-for="w in ['92%', '100%', '84%', '96%', '60%']"
                    :key="w"
                    class="fz-skeleton h-3.5"
                    :style="{ width: w }"
                />
            </section>

            <!-- Result -->
            <article v-else-if="result?.summary" class="bg-card mt-8 rounded-lg" aria-label="Summary">
                <header class="flex flex-wrap items-center gap-3 p-6 pb-0 sm:p-8 sm:pb-0">
                    <a
                        :href="result.url"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="group flex min-w-0 flex-1 items-center gap-3"
                    >
                        <span
                            class="bg-tile-void text-ink-on-dark inline-flex size-10 shrink-0 items-center justify-center rounded-sm"
                            ><ExternalLink :size="17" aria-hidden="true"
                        /></span>
                        <span class="min-w-0">
                            <span class="block truncate text-[15px] font-medium group-hover:underline">{{
                                linkHost(result.url)
                            }}</span>
                            <span class="text-ink-muted block truncate font-mono text-[12px]"
                                >{{ result.content_length?.toLocaleString('en-GB') }} characters read</span
                            >
                        </span>
                    </a>
                </header>
                <div class="prose max-w-none whitespace-pre-line p-6 text-[16px] sm:p-8">{{ result.summary }}</div>
                <footer class="flex flex-wrap justify-end gap-2 px-6 pb-6 sm:px-8 sm:pb-8">
                    <Button
                        :icon="copied ? Check : Copy"
                        :class="copied ? '!bg-live !text-ink-on-bright' : ''"
                        @click="copy"
                        >{{ copied ? 'Copied' : 'Copy' }}</Button
                    >
                    <Button variant="primary" :icon="BookmarkPlus" :loading="saving" @click="saveAsNote"
                        >Save as note</Button
                    >
                </footer>
            </article>

            <p v-else class="text-ink-muted mt-8 text-center text-[13px]">
                Public link notes are summarized automatically; this is for links you just want to read.
            </p>
        </div>
    </FluidAppLayout>
</template>

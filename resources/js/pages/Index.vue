<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import { Ghost, BookOpen, Folder, ArrowRight } from '@lucide/vue';
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { motionAllowed } from '@/lib/motion';
import { resolveTagColor } from '@/lib/tagColor';

defineProps<{
    canRegister?: boolean;
    stats?: {
        notesCount: number;
        tagsCount: number;
        recentNotes: Array<{
            id: string;
            name: string;
            description: string | null;
            tags: Array<{ id: string; name: string; color: string }>;
        }>;
    };
}>();

const page = usePage();
const isLoggedIn = computed(() => !!page.props.auth?.user);

const sentences = [
    'What brings you here?',
    'This place is awful',
    'Cold, dark, freeze, Symbol of death',
    'But, this is me.',
];

const currentIndex = ref(0);
const isVisible = ref(true);
let intervalId: number | null = null;

const nextSentence = () => {
    // Reduced motion: swap the sentence in place, no fade.
    if (!motionAllowed()) {
        currentIndex.value = (currentIndex.value + 1) % sentences.length;
        return;
    }
    isVisible.value = false;
    setTimeout(() => {
        currentIndex.value = (currentIndex.value + 1) % sentences.length;
        isVisible.value = true;
    }, 240);
};

onMounted(() => {
    intervalId = window.setInterval(nextSentence, 3000);
});

onUnmounted(() => {
    if (intervalId) clearInterval(intervalId);
});
</script>

<template>
    <Head title="Soul" />

    <div class="bg-canvas flex min-h-[100dvh] flex-col">
        <section class="flex flex-1 flex-col items-center justify-center px-6 py-16">
            <div class="mx-auto flex max-w-4xl flex-col items-center text-center">
                <!-- The ghost, orbited: Soul's single presence -->
                <Link
                    :href="isLoggedIn ? '/dashboard' : '/login'"
                    class="group relative mb-12 inline-flex size-44 items-center justify-center"
                    :aria-label="isLoggedIn ? 'Open the dashboard' : 'Sign in'"
                >
                    <svg
                        class="absolute inset-0 size-full transition-transform duration-slow ease-soft group-hover:rotate-[-8deg]"
                        viewBox="0 0 200 200"
                        fill="none"
                        aria-hidden="true"
                    >
                        <g transform="rotate(-22 100 100)">
                            <path
                                d="M12 100a88 30 0 0 1 176 0"
                                stroke="var(--tile-lime)"
                                stroke-width="7"
                                stroke-linecap="round"
                            />
                        </g>
                        <circle cx="100" cy="100" r="58" fill="var(--tile-void)" />
                        <g transform="rotate(-22 100 100)">
                            <path
                                d="M188 100a88 30 0 0 1-176 0"
                                stroke="var(--tile-lime)"
                                stroke-width="7"
                                stroke-linecap="round"
                            />
                        </g>
                    </svg>
                    <Ghost
                        :size="52"
                        :stroke-width="1.5"
                        class="text-tile-lime relative transition-transform duration-fast ease-spring group-hover:-rotate-6"
                    />
                </Link>

                <h1 class="text-display-xl text-balance">
                    Domain of
                    <span class="text-accent-text">Silence</span>
                </h1>

                <p
                    class="text-ink-muted mx-auto mt-8 flex min-h-[4.5rem] max-w-2xl items-center justify-center text-body-lg sm:text-[22px]"
                    aria-live="polite"
                >
                    <transition
                        enter-active-class="transition-[opacity,transform] duration-slow ease-soft"
                        enter-from-class="opacity-0 translate-y-3"
                        leave-active-class="transition-[opacity,transform] duration-fast ease-exit"
                        leave-to-class="opacity-0 -translate-y-2"
                    >
                        <span v-if="isVisible" :key="currentIndex" class="block">{{ sentences[currentIndex] }}</span>
                    </transition>
                </p>

                <div class="mt-12 flex items-center justify-center gap-3">
                    <Link
                        :href="isLoggedIn ? '/dashboard' : '/login'"
                        class="group bg-accent text-ink-on-accent hover:bg-accent-hover inline-flex h-12 items-center gap-2 rounded-pill px-7 text-[15px] font-medium transition-[background-color,transform] duration-fast ease-spring active:scale-[0.96]"
                    >
                        {{ isLoggedIn ? 'Dashboard' : 'Get Started' }}
                        <ArrowRight :size="18" class="fz-nudge" />
                    </Link>
                </div>
            </div>
        </section>

        <!-- Stats (public) -->
        <section v-if="stats" class="px-6 pb-12">
            <div class="mx-auto grid max-w-4xl gap-3 sm:grid-cols-2">
                <div class="bg-card flex items-center gap-4 rounded-lg p-6">
                    <span
                        class="bg-tile-lilac text-ink-on-bright inline-flex size-11 items-center justify-center rounded-md"
                        ><BookOpen :size="18"
                    /></span>
                    <div>
                        <p class="text-ink-muted text-[13px]">Notes</p>
                        <p class="font-mono text-2xl tabular-nums">{{ stats.notesCount || 0 }}</p>
                    </div>
                </div>
                <div class="bg-card flex items-center gap-4 rounded-lg p-6">
                    <span
                        class="bg-tile-deep text-ink-on-dark inline-flex size-11 items-center justify-center rounded-md"
                        ><Folder :size="18"
                    /></span>
                    <div>
                        <p class="text-ink-muted text-[13px]">Tags</p>
                        <p class="font-mono text-2xl tabular-nums">{{ stats.tagsCount || 0 }}</p>
                    </div>
                </div>
                <div v-if="stats.recentNotes && stats.recentNotes.length > 0" class="sm:col-span-2">
                    <h2 class="section-title mb-3 mt-3">Recent Notes</h2>
                    <div class="grid gap-3 sm:grid-cols-2">
                        <div
                            v-for="note in stats.recentNotes.slice(0, 4)"
                            :key="note.id"
                            class="bg-card rounded-lg p-5"
                        >
                            <h3 class="text-[15px] font-medium">{{ note.name }}</h3>
                            <p class="text-ink-muted mt-1 line-clamp-2 text-[13px]">
                                {{ note.description || 'No description' }}
                            </p>
                            <div v-if="note.tags.length > 0" class="mt-3 flex flex-wrap gap-3">
                                <span
                                    v-for="tag in note.tags.slice(0, 3)"
                                    :key="tag.id"
                                    class="text-ink-muted inline-flex items-center gap-1.5 text-[12px]"
                                >
                                    <span
                                        class="size-2 rounded-pill"
                                        :style="{ background: resolveTagColor(tag.color) }"
                                    />{{ tag.name }}
                                </span>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <footer class="px-6 pb-8 pt-4">
            <p class="text-ink-muted text-center text-sm">
                Built with
                <span class="text-negative inline-block transition-transform hover:-rotate-6">&hearts;</span> using
                Laravel & Vue 3
            </p>
        </footer>
    </div>
</template>

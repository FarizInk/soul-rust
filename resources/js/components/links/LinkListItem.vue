<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import type { ShortLink } from '@/types/links';
import { linkState, prettyDestination } from '@/types/links';

const props = defineProps<{
    link: ShortLink;
    href: string;
    selected: boolean;
}>();

const state = computed(() => linkState(props.link));
</script>

<template>
    <Link
        :href="href"
        :only="['selected', 'stats', 'filters']"
        preserve-state
        preserve-scroll
        class="group relative block rounded-md px-4 py-3.5 transition-colors duration-fast"
        :class="selected ? 'bg-control' : 'hover:bg-card'"
        :aria-current="selected ? 'true' : undefined"
    >
        <span v-if="selected" class="absolute inset-y-3 left-0 w-1 rounded-pill bg-accent" aria-hidden="true" />
        <div class="flex items-baseline gap-3">
            <p
                class="min-w-0 flex-1 truncate font-mono text-[14px] leading-6"
                :class="state === 'live' ? '' : 'text-ink-muted'"
            >
                <span class="text-ink-muted">/s/</span>{{ link.slug }}
            </p>
            <span
                class="shrink-0 font-mono text-[12px] text-ink-muted tabular-nums"
                :title="`${link.clicks_count} clicks`"
            >
                {{ link.clicks_count.toLocaleString() }}
            </span>
        </div>
        <p class="mt-0.5 truncate text-[13px] leading-5" :class="link.title ? 'text-ink' : 'text-ink-muted'">
            {{ link.title || prettyDestination(link.destination_url) }}
        </p>
        <p v-if="link.title" class="truncate text-[12px] leading-5 text-ink-muted">
            {{ prettyDestination(link.destination_url) }}
        </p>
        <span
            v-if="state !== 'live'"
            class="mt-2 inline-flex h-6 items-center rounded-pill bg-sunken px-2.5 text-[12px] text-ink-muted"
        >
            {{ state === 'off' ? 'Turned off' : 'Expired' }}
        </span>
    </Link>
</template>

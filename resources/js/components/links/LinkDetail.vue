<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { ArrowLeft, Check, Copy, ExternalLink, MoreHorizontal, Pencil, Power, Trash2 } from '@lucide/vue';
import { DropdownMenuItem, DropdownMenuSeparator } from 'reka-ui';
import { computed, ref, watch } from 'vue';
import FilterTabs from '@/components/ds/FilterTabs.vue';
import DockMenu from '@/components/shell/DockMenu.vue';
import { useConfirm } from '@/composables/useConfirm';
import linksRoute from '@/routes/links';
import type { ShortLink, ShortLinkStats, StatsRange } from '@/types/links';
import { linkState } from '@/types/links';
import RankList from './RankList.vue';

const props = defineProps<{
    link: ShortLink;
    stats: ShortLinkStats;
    backHref: string;
    search: string;
    justCopied?: boolean;
}>();
const emit = defineEmits<{ edit: [] }>();
const confirm = useConfirm();

const state = computed(() => linkState(props.link));
const base = computed(() => props.link.short_url.replace(/^https?:\/\//, '').slice(0, -props.link.slug.length));

// ---- Copy ----
const copied = ref(false);
async function copy() {
    try {
        await navigator.clipboard.writeText(props.link.short_url);
        copied.value = true;
        setTimeout(() => (copied.value = false), 1600);
    } catch {
        window.prompt('Copy the short link', props.link.short_url);
    }
}
// The page copies a link it just created; show that here too.
watch(
    () => props.justCopied,
    (yes) => {
        if (!yes) return;
        copied.value = true;
        setTimeout(() => (copied.value = false), 1600);
    },
    { immediate: true },
);

// ---- Range ----
const range = computed<StatsRange>({
    get: () => props.stats.range,
    set: (value) =>
        router.get(
            linksRoute.index().url,
            {
                link: props.link.id,
                range: value,
                ...(props.search ? { search: props.search } : {}),
            },
            {
                only: ['stats', 'filters'],
                preserveState: true,
                preserveScroll: true,
                replace: true,
            },
        ),
});
const ranges: Array<{ value: StatsRange; label: string }> = [
    { value: '7d', label: '7 days' },
    { value: '30d', label: '30 days' },
    { value: '90d', label: '90 days' },
    { value: 'all', label: 'All time' },
];

const rangeLabel = computed(() =>
    props.stats.range === 'all' ? 'all time' : `last ${props.stats.range.replace('d', ' days')}`,
);

// ---- Chart ----
const peak = computed(() => Math.max(1, ...props.stats.daily.map((d) => d.clicks)));
const dayLabel = (date: string, opts: Intl.DateTimeFormatOptions = { day: 'numeric', month: 'short' }) =>
    new Date(`${date}T00:00:00`).toLocaleDateString('en-GB', opts);
const firstDay = computed(() => props.stats.daily[0]?.date);
const lastDay = computed(() => props.stats.daily.at(-1)?.date);

// ---- Labels ----
const regionNames = typeof Intl.DisplayNames === 'function' ? new Intl.DisplayNames(['en'], { type: 'region' }) : null;
const countryName = (code: string) => (code.length === 2 && regionNames ? (regionNames.of(code) ?? code) : code);
const capitalize = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

const lastClicked = computed(() => {
    if (!props.link.last_clicked_at) return 'Never clicked';
    return `Last click ${new Date(props.link.last_clicked_at).toLocaleString('en-GB', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })}`;
});
const expiresLabel = computed(() =>
    props.link.expires_at
        ? new Date(props.link.expires_at).toLocaleString('en-GB', {
              day: 'numeric',
              month: 'short',
              year: 'numeric',
              hour: '2-digit',
              minute: '2-digit',
          })
        : null,
);

function toggle() {
    router.patch(
        linksRoute.toggle(props.link.id).url,
        {},
        { preserveScroll: true, only: ['links', 'selected', 'stats', 'flash'] },
    );
}

async function destroy() {
    const ok = await confirm({
        title: `Delete /s/${props.link.slug}?`,
        body: `The address stops working and its ${props.link.clicks_count} recorded ${props.link.clicks_count === 1 ? 'click is' : 'clicks are'} deleted too. To pause it instead, turn it off.`,
        confirmLabel: 'Delete link',
        tone: 'danger',
    });
    if (ok) router.delete(linksRoute.destroy(props.link.id).url);
}
</script>

<template>
    <article class="flex min-w-0 flex-col gap-4" :aria-label="`Short link /s/${link.slug}`">
        <Link
            :href="backHref"
            class="inline-flex items-center gap-1.5 self-start text-[13px] text-ink-muted hover:text-ink lg:hidden"
        >
            <ArrowLeft :size="15" /> All links
        </Link>

        <!-- The address itself is the hero: base quiet, slug loud. -->
        <header class="rounded-lg bg-card p-6 md:p-8">
            <div class="flex items-start gap-3">
                <h2
                    class="min-w-0 flex-1 font-mono leading-tight break-all"
                    :class="state === 'live' ? '' : 'text-ink-muted'"
                >
                    <span class="block text-[14px] text-ink-muted md:text-[15px]">{{ base }}</span>
                    <span class="block text-[clamp(28px,4.2vw,48px)] font-medium tracking-tight">{{ link.slug }}</span>
                </h2>
                <DockMenu :label="`Actions for /s/${link.slug}`" side="bottom" align="end">
                    <template #trigger>
                        <button
                            type="button"
                            class="inline-flex size-10 shrink-0 items-center justify-center rounded-pill text-ink-muted hover:bg-control hover:text-ink"
                            :aria-label="`Actions for /s/${link.slug}`"
                        >
                            <MoreHorizontal :size="18" />
                        </button>
                    </template>
                    <DropdownMenuItem class="fz-menu-item" @select="emit('edit')"
                        ><Pencil :size="16" /> Edit</DropdownMenuItem
                    >
                    <DropdownMenuItem class="fz-menu-item" @select="toggle"
                        ><Power :size="16" /> {{ link.is_active ? 'Turn off' : 'Turn on' }}</DropdownMenuItem
                    >
                    <DropdownMenuSeparator class="mx-2 my-1.5 h-px bg-control" />
                    <DropdownMenuItem class="fz-menu-item !text-negative" @select="destroy"
                        ><Trash2 :size="16" class="!text-negative" /> Delete</DropdownMenuItem
                    >
                </DockMenu>
            </div>

            <p v-if="link.title" class="mt-3 text-[15px] font-medium">
                {{ link.title }}
            </p>
            <a
                :href="link.destination_url"
                target="_blank"
                rel="noopener noreferrer"
                class="mt-1 inline-flex max-w-full items-center gap-1.5 text-[13px] text-ink-muted hover:text-ink"
                :title="link.destination_url"
            >
                <span class="truncate">Goes to {{ link.destination_url }}</span>
                <ExternalLink :size="13" class="shrink-0" aria-hidden="true" />
            </a>

            <div class="mt-6 flex flex-wrap items-center gap-2">
                <button
                    type="button"
                    class="inline-flex h-10 items-center gap-2 rounded-pill bg-accent px-4 text-[14px] font-medium text-ink-on-accent transition-[background-color,transform] duration-fast ease-spring hover:bg-accent-hover active:scale-[0.96]"
                    @click="copy"
                >
                    <component :is="copied ? Check : Copy" :size="16" aria-hidden="true" />
                    {{ copied ? 'Copied' : 'Copy link' }}
                </button>
                <span
                    class="inline-flex h-8 items-center gap-2 rounded-pill px-3 text-[13px]"
                    :class="state === 'live' ? 'bg-sunken text-ink' : 'bg-sunken text-ink-muted'"
                >
                    <span
                        class="size-2 rounded-pill"
                        :class="state === 'live' ? 'bg-live' : 'bg-ink-muted'"
                        aria-hidden="true"
                    />
                    {{ state === 'live' ? 'Live' : state === 'off' ? 'Turned off' : 'Expired' }}
                </span>
                <span v-if="expiresLabel && state === 'live'" class="text-[13px] text-ink-muted"
                    >until {{ expiresLabel }}</span
                >
                <span class="ml-auto text-[13px] text-ink-muted">{{ lastClicked }}</span>
            </div>
        </header>

        <!-- Traffic -->
        <section class="rounded-lg bg-tile-void p-6 text-ink-on-dark md:p-8" aria-label="Clicks">
            <div class="flex flex-wrap items-start justify-between gap-4">
                <dl class="flex flex-wrap gap-x-10 gap-y-3">
                    <div>
                        <dt class="text-[13px] text-ink-on-dark-muted">Clicks, {{ rangeLabel }}</dt>
                        <dd class="text-display tabular-nums">
                            {{ stats.totals.clicks.toLocaleString() }}
                        </dd>
                    </div>
                    <div>
                        <dt class="text-[13px] text-ink-on-dark-muted">Unique visitors</dt>
                        <dd class="text-display tabular-nums">
                            {{ stats.totals.unique_visitors.toLocaleString() }}
                        </dd>
                    </div>
                </dl>
                <FilterTabs v-model="range" :options="ranges" label="Time range" class="fz-on-dark" />
            </div>

            <div
                class="mt-8 flex h-40 items-end gap-[3px]"
                role="img"
                :aria-label="`Clicks per day from ${firstDay ? dayLabel(firstDay) : ''} to ${lastDay ? dayLabel(lastDay) : ''}, peak ${peak}`"
            >
                <span
                    v-for="(d, i) in stats.daily"
                    :key="d.date"
                    class="min-w-0 flex-1 rounded-[3px] transition-[height] duration-slow ease-soft"
                    :class="i === stats.daily.length - 1 ? 'bg-accent' : d.clicks ? 'bg-tile-violet' : 'bg-tile-deep'"
                    :style="{
                        height: `${d.clicks ? Math.max(4, (d.clicks / peak) * 100) : 2}%`,
                    }"
                    :title="`${dayLabel(d.date, { weekday: 'short', day: 'numeric', month: 'short' })}: ${d.clicks} ${d.clicks === 1 ? 'click' : 'clicks'}`"
                />
            </div>
            <div class="mt-3 flex justify-between font-mono text-[11px] text-ink-on-dark-muted">
                <span>{{ firstDay ? dayLabel(firstDay) : '' }}</span>
                <span>Today</span>
            </div>

            <p class="mt-5 text-[12px] text-ink-on-dark-muted">
                Bots and link previews are left out<template v-if="stats.totals.bot_clicks"
                    >: {{ stats.totals.bot_clicks.toLocaleString() }} in this range</template
                >. Days follow {{ stats.timezone }}.
            </p>
        </section>

        <!-- Where clicks come from -->
        <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
            <RankList title="Referrers" :items="stats.referrers" />
            <RankList title="Countries" :items="stats.countries" :format="countryName" />
            <RankList title="Devices" :items="stats.devices" :format="capitalize" />
            <RankList title="Browsers" :items="stats.browsers" />
            <RankList title="Operating systems" :items="stats.os" />
        </div>
    </article>
</template>

<style scoped>
/* FilterTabs on the dark traffic tile. */
.fz-on-dark :deep([role='radio'][aria-checked='false']) {
    background: var(--tile-deep);
    color: var(--ink-on-dark-muted);
}
.fz-on-dark :deep([role='radio'][aria-checked='false']:hover) {
    color: var(--ink-on-dark);
}
.fz-on-dark :deep([role='radio'][aria-checked='true']) {
    background: var(--ink-on-dark);
    color: var(--tile-void);
}
</style>

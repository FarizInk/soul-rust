<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { Check, Music, ShieldCheck } from '@lucide/vue';
import { computed, ref } from 'vue';
import { generate } from '@/actions/App/Http/Controllers/SpotifyController';
import Button from '@/components/ds/Button.vue';
import PageHeader from '@/components/ds/PageHeader.vue';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';

interface Props {
    scopes?: string[];
    spotify?: {
        connected: boolean;
        token_type?: string | null;
        scope?: string | null;
        updated_at?: string | null;
    };
}

const props = withDefaults(defineProps<Props>(), {
    scopes: () => [],
    spotify: () => ({ connected: false }),
});

const form = useForm({
    scopes: [] as string[],
});

const error = ref('');

const toggleScope = (scope: string) => {
    const index = form.scopes.indexOf(scope);
    if (index > -1) {
        form.scopes.splice(index, 1);
    } else {
        form.scopes.push(scope);
    }
};

const handleSubmit = () => {
    error.value = '';
    form.post(generate.form().action, {
        onError: (errors) => {
            error.value = Object.values(errors)[0] || 'Failed to generate authorization URL';
        },
    });
};

const formatScope = (scope: string) => {
    return scope
        .split('-')
        .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
        .join(' ');
};

const selectedCount = computed(() => form.scopes.length);
const allSelected = computed(() => form.scopes.length === props.scopes.length);

const toggleAll = () => {
    if (allSelected.value) {
        form.scopes = [];
    } else {
        form.scopes = [...props.scopes];
    }
};

const grantedScopes = computed(() => (props.spotify?.scope ?? '').split(/\s+/).filter(Boolean));
const refreshed = computed(() =>
    props.spotify?.updated_at
        ? new Date(props.spotify.updated_at).toLocaleString('en-GB', {
              day: 'numeric',
              month: 'short',
              hour: '2-digit',
              minute: '2-digit',
          })
        : null,
);
</script>

<template>
    <Head title="Spotify" />

    <FluidAppLayout>
        <PageHeader title="Spotify" subtitle="Connect your account so fariz.dev can show what you are listening to." />

        <section class="mt-8 grid gap-3 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]">
            <!-- Status -->
            <div class="bg-tile-void text-ink-on-dark flex flex-col justify-between gap-8 rounded-lg p-6 sm:p-8">
                <div class="flex items-center gap-4">
                    <span
                        class="bg-tile-violet inline-flex size-14 items-center justify-center rounded-md"
                        aria-hidden="true"
                        ><Music :size="24"
                    /></span>
                    <div>
                        <p class="text-title">{{ spotify?.connected ? 'Connected' : 'Not connected' }}</p>
                        <p class="text-ink-on-dark-muted mt-0.5 inline-flex items-center gap-2 text-[13px]">
                            <span
                                class="size-2 rounded-pill"
                                :class="
                                    spotify?.connected
                                        ? 'bg-live shadow-[0_0_0_4px_color-mix(in_oklab,var(--live)_25%,transparent)]'
                                        : 'bg-ink-on-dark-muted'
                                "
                                aria-hidden="true"
                            />
                            {{
                                spotify?.connected
                                    ? refreshed
                                        ? `Token refreshed ${refreshed}`
                                        : 'Token stored'
                                    : 'No token stored yet'
                            }}
                        </p>
                    </div>
                </div>
                <div v-if="grantedScopes.length">
                    <p class="text-ink-on-dark-muted mb-2 text-[13px]">Allowed</p>
                    <div class="flex flex-wrap gap-1.5">
                        <span
                            v-for="sc in grantedScopes"
                            :key="sc"
                            class="bg-tile-deep inline-flex h-7 items-center rounded-pill px-3 font-mono text-[11px]"
                            >{{ sc }}</span
                        >
                    </div>
                </div>
                <p v-else class="text-ink-on-dark-muted text-sm">
                    Pick what Soul may read, then connect. You can reconnect any time to change it.
                </p>
            </div>

            <!-- Authorize -->
            <form class="bg-card flex flex-col gap-5 rounded-lg p-6 sm:p-8" @submit.prevent="handleSubmit">
                <div class="flex items-center justify-between gap-3">
                    <h2 class="text-title">{{ spotify?.connected ? 'Reconnect' : 'Connect' }}</h2>
                    <button type="button" class="text-ink-muted hover:text-ink text-[13px]" @click="toggleAll">
                        {{ allSelected ? 'Clear all' : 'Select all' }}
                    </button>
                </div>
                <div class="flex flex-wrap gap-1.5" role="group" aria-label="Permissions">
                    <button
                        v-for="scope in scopes"
                        :key="scope"
                        type="button"
                        :aria-pressed="form.scopes.includes(scope)"
                        class="inline-flex h-9 items-center gap-1.5 rounded-pill px-3.5 text-[13px] transition-colors"
                        :class="
                            form.scopes.includes(scope)
                                ? 'bg-ink text-card'
                                : 'bg-control text-ink-muted hover:text-ink'
                        "
                        @click="toggleScope(scope)"
                    >
                        <Check v-if="form.scopes.includes(scope)" :size="14" aria-hidden="true" />
                        {{ formatScope(scope) }}
                    </button>
                </div>
                <p v-if="error" class="fz-field-error" role="alert">{{ error }}</p>
                <div class="mt-auto flex flex-wrap items-center justify-between gap-3">
                    <p class="text-ink-muted inline-flex items-center gap-2 text-[13px]">
                        <ShieldCheck :size="15" aria-hidden="true" /> You approve this on spotify.com.
                    </p>
                    <Button type="submit" variant="primary" :loading="form.processing" :disabled="selectedCount === 0">
                        Continue to Spotify{{ selectedCount ? ` · ${selectedCount}` : '' }}
                    </Button>
                </div>
            </form>
        </section>
    </FluidAppLayout>
</template>

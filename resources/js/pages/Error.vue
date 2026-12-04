<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { Ghost } from '@lucide/vue';
import { computed } from 'vue';
import Button from '@/components/ds/Button.vue';
import EmptyState from '@/components/ds/EmptyState.vue';
import { home } from '@/routes';

// Rendered by laravel-rust for errors on Inertia routes (`HandleInertiaRequests::error_page`).
const props = defineProps<{ error: { status: number; message: string } }>();

const title = computed(() => (props.error.status === 404 ? 'Nothing here' : `Error ${props.error.status}`));
</script>

<template>
    <Head :title="title" />
    <main class="bg-canvas text-ink flex min-h-svh items-center justify-center">
        <EmptyState :icon="Ghost" :title="title" :body="error.message">
            <Link :href="home()">
                <Button variant="primary">Back home</Button>
            </Link>
        </EmptyState>
    </main>
</template>

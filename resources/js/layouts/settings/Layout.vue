<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { KeyRound, Palette, UserRound } from '@lucide/vue';
import { useCurrentUrl } from '@/composables/useCurrentUrl';
import { toUrl } from '@/lib/utils';
import { edit as editAppearance } from '@/routes/appearance';
import { edit as editProfile } from '@/routes/profile';
import { edit as editPassword } from '@/routes/user-password';

const tabs = [
    { title: 'Profile', href: editProfile(), icon: UserRound },
    { title: 'Password', href: editPassword(), icon: KeyRound },
    { title: 'Appearance', href: editAppearance(), icon: Palette },
];
const { isCurrentUrl } = useCurrentUrl();
</script>

<template>
    <div class="mx-auto max-w-[760px]">
        <h1 class="text-display">Settings</h1>
        <p class="text-ink-muted mt-2 text-[15px]">Your account, sign-in security and how Soul looks on this device.</p>

        <nav class="-mx-1 mt-8 flex gap-1.5 overflow-x-auto px-1 pb-1 [scrollbar-width:none]" aria-label="Settings">
            <Link
                v-for="tab in tabs"
                :key="toUrl(tab.href)"
                :href="tab.href"
                class="inline-flex h-10 shrink-0 items-center gap-2 rounded-pill px-4 text-sm font-medium transition-colors"
                :class="isCurrentUrl(tab.href) ? 'bg-ink text-card' : 'bg-control text-ink-muted hover:text-ink'"
                :aria-current="isCurrentUrl(tab.href) ? 'page' : undefined"
                preserve-scroll
            >
                <component :is="tab.icon" :size="16" aria-hidden="true" />
                {{ tab.title }}
            </Link>
        </nav>

        <div class="mt-6 flex flex-col gap-4">
            <slot />
        </div>
    </div>
</template>

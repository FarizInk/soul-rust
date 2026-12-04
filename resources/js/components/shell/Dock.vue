<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { Ghost, LogOut, Menu, Monitor, Moon, Plus, Search, Settings, Sun } from '@lucide/vue';
import { DropdownMenuItem, DropdownMenuSeparator } from 'reka-ui';
import { computed, ref } from 'vue';
import Modal from '@/components/ds/Modal.vue';
import { useCommandPalette } from '@/composables/useCommandPalette';
import { useConfirm } from '@/composables/useConfirm';
import { useTheme } from '@/composables/useTheme';
import type { NavItem } from '@/config/nav';
import { destinationGroups, isActive, mobilePrimary, newItems, settingsItem } from '@/config/nav';
import { dashboard, logout } from '@/routes';
import DockMenu from './DockMenu.vue';

const page = usePage();
const { open: openPalette } = useCommandPalette();
const { mode, resolved, setMode, toggle } = useTheme();
const confirm = useConfirm();
const menuOpen = ref(false);

const user = computed(() => page.props.auth?.user as { name?: string; email?: string } | undefined);
const initials = computed(() =>
    (user.value?.name ?? 'S')
        .split(/\s+/)
        .map((p) => p[0])
        .slice(0, 2)
        .join('')
        .toUpperCase(),
);
const active = (item: NavItem) => isActive(item, page.url);

const go = (item: NavItem) => {
    menuOpen.value = false;
    if (item.external) window.location.assign(item.href);
    else router.visit(item.href);
};

const signOut = async () => {
    menuOpen.value = false;
    if (await confirm({ title: 'Sign out of Soul?', confirmLabel: 'Sign out' })) router.post(logout().url);
};

const themes = [
    { value: 'dark', label: 'Dark', icon: Moon },
    { value: 'light', label: 'Light', icon: Sun },
    { value: 'system', label: 'Auto', icon: Monitor },
] as const;
</script>

<template>
    <div
        class="fz-dock pointer-events-none fixed inset-x-0 bottom-0 z-40 flex justify-center px-3 pb-[max(0.75rem,env(safe-area-inset-bottom))]"
    >
        <!-- Desktop dock -->
        <nav
            aria-label="Main"
            class="bg-raised shadow-pop pointer-events-auto hidden items-center gap-1 rounded-pill p-1.5 lg:flex"
        >
            <Link :href="dashboard().url" class="fz-dock-logo" aria-label="Soul home">
                <Ghost :size="20" aria-hidden="true" />
            </Link>
            <template v-for="group in destinationGroups" :key="group.id">
                <span class="bg-control mx-1 h-6 w-px" aria-hidden="true" />
                <component
                    :is="item.external ? 'a' : Link"
                    v-for="item in group.items"
                    :key="item.id"
                    :href="item.href"
                    class="fz-dock-item group"
                    :data-active="active(item) || undefined"
                    :aria-current="active(item) ? 'page' : undefined"
                    :aria-label="item.title"
                >
                    <component :is="item.icon" :size="19" aria-hidden="true" />
                    <span class="fz-dock-label">{{ item.title }}</span>
                    <span class="fz-dock-tip" aria-hidden="true">{{ item.title }}</span>
                </component>
            </template>
            <span class="bg-control mx-1 h-6 w-px" aria-hidden="true" />

            <DockMenu label="Create">
                <template #trigger>
                    <button
                        type="button"
                        class="bg-accent text-ink-on-accent hover:bg-accent-hover inline-flex h-11 items-center gap-1.5 rounded-pill pl-3.5 pr-4 text-sm font-medium transition-[background-color,transform] duration-fast ease-spring active:scale-[0.96]"
                    >
                        <Plus :size="18" aria-hidden="true" /> New
                    </button>
                </template>
                <DropdownMenuItem v-for="item in newItems" :key="item.id" class="fz-menu-item" @select="go(item)">
                    <component :is="item.icon" :size="16" /> {{ item.title }}
                </DropdownMenuItem>
            </DockMenu>

            <button type="button" class="fz-dock-item group" aria-label="Search (⌘K)" @click="openPalette">
                <Search :size="19" aria-hidden="true" />
                <span class="fz-dock-tip" aria-hidden="true">Search <kbd class="font-mono">⌘K</kbd></span>
            </button>
            <button
                type="button"
                class="fz-dock-item group"
                :aria-label="resolved === 'dark' ? 'Switch to light theme' : 'Switch to dark theme'"
                @click="toggle"
            >
                <Sun v-if="resolved === 'dark'" :size="19" aria-hidden="true" />
                <Moon v-else :size="19" aria-hidden="true" />
                <span class="fz-dock-tip" aria-hidden="true">{{
                    resolved === 'dark' ? 'Light theme' : 'Dark theme'
                }}</span>
            </button>

            <DockMenu label="Account" align="end">
                <template #trigger>
                    <button
                        type="button"
                        class="bg-tile-lilac text-ink-on-bright ml-0.5 inline-flex size-11 items-center justify-center rounded-pill font-mono text-[13px] font-medium transition-transform duration-fast ease-spring hover:-rotate-6 active:scale-90"
                    >
                        {{ initials }}
                    </button>
                </template>
                <div class="px-3 pb-2 pt-1.5">
                    <p class="text-sm font-medium">{{ user?.name }}</p>
                    <p class="text-ink-muted truncate text-xs">{{ user?.email }}</p>
                </div>
                <DropdownMenuItem class="fz-menu-item" @select="go(settingsItem)"
                    ><Settings :size="16" /> Settings</DropdownMenuItem
                >
                <DropdownMenuSeparator class="bg-control mx-2 my-1.5 h-px" />
                <DropdownMenuItem class="fz-menu-item" @select="signOut"
                    ><LogOut :size="16" /> Sign out</DropdownMenuItem
                >
            </DockMenu>
        </nav>

        <!-- Mobile dock -->
        <nav
            aria-label="Main"
            class="bg-raised shadow-pop pointer-events-auto flex w-full max-w-[420px] items-center justify-between gap-1 rounded-pill p-1.5 lg:hidden"
        >
            <Link
                v-for="item in mobilePrimary"
                :key="item.id"
                :href="item.href"
                class="fz-dock-item flex-1"
                :data-active="active(item) || undefined"
                :aria-current="active(item) ? 'page' : undefined"
                :aria-label="item.title"
            >
                <component :is="item.icon" :size="20" aria-hidden="true" />
            </Link>
            <Link
                :href="newItems[0].href"
                class="bg-accent text-ink-on-accent inline-flex size-11 shrink-0 items-center justify-center rounded-pill"
                aria-label="New note"
            >
                <Plus :size="20" aria-hidden="true" />
            </Link>
            <button type="button" class="fz-dock-item flex-1" aria-label="Open menu" @click="menuOpen = true">
                <Menu :size="20" aria-hidden="true" />
            </button>
        </nav>

        <Modal v-model:open="menuOpen" title="Soul" :description="user?.email">
            <div v-for="group in destinationGroups" :key="group.id" class="flex flex-col gap-2">
                <p class="text-label text-ink-muted">{{ group.label }}</p>
                <div class="grid grid-cols-3 gap-2">
                    <button
                        v-for="item in group.items"
                        :key="item.id"
                        type="button"
                        class="flex flex-col items-start gap-3 rounded-md p-3 text-left text-[13px] font-medium transition-colors"
                        :class="active(item) ? 'bg-accent text-ink-on-accent' : 'bg-control hover:bg-control-hover'"
                        @click="go(item)"
                    >
                        <component :is="item.icon" :size="20" aria-hidden="true" />
                        {{ item.title }}
                    </button>
                </div>
            </div>
            <div class="fz-seg" role="radiogroup" aria-label="Theme">
                <button
                    v-for="t in themes"
                    :key="t.value"
                    type="button"
                    role="radio"
                    :aria-checked="mode === t.value"
                    class="inline-flex flex-1 items-center justify-center gap-2 rounded-pill py-2 text-[13px] font-medium"
                    :class="mode === t.value ? 'bg-ink text-card' : 'text-ink-muted'"
                    @click="setMode(t.value)"
                >
                    <component :is="t.icon" :size="15" /> {{ t.label }}
                </button>
            </div>
            <div class="flex gap-2">
                <button
                    type="button"
                    class="bg-control hover:bg-control-hover flex h-11 flex-1 items-center justify-center gap-2 rounded-pill text-sm"
                    @click="go(settingsItem)"
                >
                    <Settings :size="16" /> Settings
                </button>
                <button
                    type="button"
                    class="bg-control hover:bg-control-hover flex h-11 flex-1 items-center justify-center gap-2 rounded-pill text-sm"
                    @click="signOut"
                >
                    <LogOut :size="16" /> Sign out
                </button>
            </div>
        </Modal>
    </div>
</template>

<style>
.fz-dock-item {
    position: relative;
    display: inline-flex;
    height: 2.75rem;
    min-width: 2.75rem;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    border-radius: var(--radius-pill);
    padding: 0 0.75rem;
    color: var(--ink-muted);
    transition:
        background-color var(--duration-fast) var(--fz-ease-smooth),
        color var(--duration-fast) var(--fz-ease-smooth),
        padding var(--duration-base) var(--fz-ease-soft);
}
.fz-dock-item:hover {
    background: var(--bg-control);
    color: var(--ink);
}
.fz-dock-item[data-active] {
    background: var(--bg-control);
    color: var(--ink);
    padding: 0 1rem 0 0.875rem;
}
.fz-dock-item[data-active] svg {
    color: var(--accent-text);
}
.fz-dock-label {
    display: none;
    font-size: 14px;
    font-weight: 500;
}
@media (min-width: 1024px) {
    .fz-dock-item[data-active] .fz-dock-label {
        display: inline;
    }
}
.fz-dock-tip {
    pointer-events: none;
    position: absolute;
    bottom: calc(100% + 14px);
    left: 50%;
    white-space: nowrap;
    border-radius: var(--radius-pill);
    background: var(--ink);
    padding: 4px 10px;
    font-size: 12px;
    font-weight: 500;
    color: var(--bg-card);
    opacity: 0;
    transform: translate(-50%, 4px);
    transition:
        opacity var(--duration-fast) var(--fz-ease-smooth),
        transform var(--duration-fast) var(--fz-ease-soft);
}
.fz-dock-item:hover .fz-dock-tip,
.fz-dock-item:focus-visible .fz-dock-tip {
    opacity: 1;
    transform: translate(-50%, 0);
}
.fz-dock-item[data-active] .fz-dock-tip {
    display: none;
}
</style>

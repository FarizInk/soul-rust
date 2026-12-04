import {
    BookOpen,
    Database,
    Hash,
    Key,
    LayoutGrid,
    Link2,
    Music,
    PenTool,
    Plus,
    Sparkles,
    Upload,
    User,
    Wallet,
} from '@lucide/vue';
import type { Component } from 'vue';
import { dashboard, spotify } from '@/routes';
import apiKeys from '@/routes/api-keys';
import backups from '@/routes/backups';
import excalidraw from '@/routes/excalidraw';
import finance from '@/routes/finance';
import links from '@/routes/links';
import notes from '@/routes/notes';
import profile from '@/routes/profile';
import summarizer from '@/routes/summarizer';
import tags from '@/routes/tags';
import tempUpload from '@/routes/temp-upload';

export interface NavItem {
    id: string;
    title: string;
    href: string;
    icon: Component;
    /** Not an Inertia page (Blade/React) — open with a full page load. */
    external?: boolean;
}

export interface NavGroup {
    id: 'workspace' | 'tools' | 'system' | 'new';
    label: string;
    items: NavItem[];
}

/** Single source of truth for navigation: the dock, the mobile menu and the
 *  command palette all read from here. */
export const navGroups: NavGroup[] = [
    {
        id: 'workspace',
        label: 'Workspace',
        items: [
            {
                id: 'dashboard',
                title: 'Dashboard',
                href: dashboard().url,
                icon: LayoutGrid,
            },
            {
                id: 'notes',
                title: 'Notes',
                href: notes.index().url,
                icon: BookOpen,
            },
            {
                id: 'drawings',
                title: 'Drawings',
                href: excalidraw.index().url,
                icon: PenTool,
                external: true,
            },
            {
                id: 'finance',
                title: 'Finance',
                href: finance.index().url,
                icon: Wallet,
            },
            { id: 'tags', title: 'Tags', href: tags.index().url, icon: Hash },
        ],
    },
    {
        id: 'tools',
        label: 'Tools',
        items: [
            {
                id: 'links',
                title: 'Links',
                href: links.index().url,
                icon: Link2,
            },
            {
                id: 'summarizer',
                title: 'Summarizer',
                href: summarizer.index().url,
                icon: Sparkles,
            },
            {
                id: 'temp-upload',
                title: 'Temp Upload',
                href: tempUpload.index().url,
                icon: Upload,
            },
            {
                id: 'spotify',
                title: 'Spotify',
                href: spotify().url,
                icon: Music,
            },
        ],
    },
    {
        id: 'system',
        label: 'System',
        items: [
            {
                id: 'backups',
                title: 'Backups',
                href: backups.index().url,
                icon: Database,
            },
            {
                id: 'api-keys',
                title: 'API Keys',
                href: apiKeys.index().url,
                icon: Key,
            },
        ],
    },
    {
        id: 'new',
        label: 'New',
        items: [
            {
                id: 'new-note',
                title: 'New note',
                href: notes.index({ query: { compose: 1 } }).url,
                icon: Plus,
            },
            {
                id: 'new-tx',
                title: 'New transaction',
                href: finance.create().url,
                icon: Plus,
            },
            {
                id: 'new-link',
                title: 'New short link',
                href: links.index({ query: { new: 1 } }).url,
                icon: Plus,
            },
            {
                id: 'new-tag',
                title: 'New tag',
                href: tags.index({ query: { new: 1 } }).url,
                icon: Plus,
            },
            {
                id: 'new-drawing',
                title: 'New drawing',
                href: excalidraw.new().url,
                icon: Plus,
                external: true,
            },
        ],
    },
];

/** Groups shown as destinations (everything except "New"). */
export const destinationGroups = navGroups.filter((g) => g.id !== 'new');

/** Mobile dock: the four most used destinations. */
export const mobilePrimary = ['dashboard', 'notes', 'finance', 'tags'].map((id) =>
    destinationGroups.flatMap((g) => g.items).find((i) => i.id === id)!,
);

export const newItems = navGroups.find((g) => g.id === 'new')!.items;

/** Command palette: flattened, tagged with the group label for sectioning. */
export const paletteItems = navGroups.flatMap((g) =>
    g.items.map((i) => ({
        id: i.id,
        label: i.title,
        group: g.label,
        icon: i.icon,
        href: i.href,
        external: i.external,
    })),
);

export const settingsItem: NavItem = {
    id: 'settings',
    title: 'Settings',
    href: profile.edit().url,
    icon: User,
};

/** True when `url` is inside the nav item's section (e.g. /notes/abc → notes). */
export function isActive(item: NavItem, url: string): boolean {
    const path = url.split('?')[0];
    const target = new URL(item.href, 'http://soul.local').pathname;
    return path === target || path.startsWith(`${target}/`);
}

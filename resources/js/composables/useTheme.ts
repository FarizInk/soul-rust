import { readonly, ref } from 'vue';
import type { Ref } from 'vue';

/**
 * Theme state — the fariz.dev model (Fariz DS).
 *
 * Modes: 'dark' (default), 'light', 'system' (follows prefers-color-scheme).
 * Dark = no attribute on <html>; light = <html data-theme="light">.
 * `.dark` mirrors the resolved dark theme for third-party code that sniffs it
 * (Excalidraw, Tiptap, legacy `dark:` utilities).
 * The mode is remembered in localStorage.theme; the Blade roots apply it before
 * first paint, so this module only keeps the DOM in sync afterwards.
 */

export type ThemeMode = 'dark' | 'light' | 'system';
export type ResolvedTheme = 'dark' | 'light';

const STORAGE_KEY = 'theme';
const LIGHT_QUERY = '(prefers-color-scheme: light)';
const THEME_COLOR: Record<ResolvedTheme, string> = { dark: '#09070f', light: '#f0edf7' };

const hasDom = () => typeof window !== 'undefined' && typeof document !== 'undefined';

// Module-level singleton — every caller shares the same state.
const mode = ref<ThemeMode>('dark');
const resolved = ref<ResolvedTheme>('dark');
let initialized = false;

function parseMode(raw: string | null): ThemeMode {
    return raw === 'light' || raw === 'system' ? raw : 'dark';
}

function readStoredMode(): ThemeMode {
    try {
        return parseMode(localStorage.getItem(STORAGE_KEY));
    } catch {
        return 'dark'; // storage blocked
    }
}

function systemPrefersLight(): boolean {
    return typeof window.matchMedia === 'function' && window.matchMedia(LIGHT_QUERY).matches;
}

function apply(): void {
    const light = mode.value === 'light' || (mode.value === 'system' && systemPrefersLight());
    resolved.value = light ? 'light' : 'dark';

    const root = document.documentElement;
    if (light) root.dataset.theme = 'light';
    else delete root.dataset.theme;
    root.classList.toggle('dark', !light);

    let meta = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
    if (!meta) {
        meta = document.createElement('meta');
        meta.name = 'theme-color';
        document.head.appendChild(meta);
    }
    meta.content = THEME_COLOR[resolved.value];
}

function init(): void {
    if (initialized || !hasDom()) return;
    initialized = true;

    mode.value = readStoredMode();
    apply();

    if (typeof window.matchMedia === 'function') {
        window.matchMedia(LIGHT_QUERY).addEventListener('change', () => {
            if (mode.value === 'system') apply();
        });
    }
}

/**
 * Boot the theme once from the client entry (app.ts) so `system` mode tracks the OS
 * on every page — including ones that never render a theme control. Safe to call
 * repeatedly and under SSR (no-op without a DOM).
 */
export function initTheme(): void {
    init();
}

function setMode(next: ThemeMode): void {
    mode.value = next;
    if (!hasDom()) return;
    apply();
    try {
        localStorage.setItem(STORAGE_KEY, next);
    } catch {
        /* storage blocked — the DOM still reflects the choice for this visit */
    }
}

/** Quick toggle: flips to the explicit opposite of what is on screen. */
function toggle(): void {
    setMode(resolved.value === 'dark' ? 'light' : 'dark');
}

export function useTheme(): {
    mode: Readonly<Ref<ThemeMode>>;
    resolved: Readonly<Ref<ResolvedTheme>>;
    setMode: (m: ThemeMode) => void;
    toggle: () => void;
} {
    init();
    return { mode: readonly(mode), resolved: readonly(resolved), setMode, toggle };
}

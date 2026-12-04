import { beforeEach, describe, expect, it, vi } from 'vitest';
import { mockMatchMedia, setMediaQuery } from '@/test/setup';

const LIGHT_QUERY = '(prefers-color-scheme: light)';
const html = () => document.documentElement;
const themeColor = () => document.querySelector('meta[name="theme-color"]')?.getAttribute('content');

async function load() {
    vi.resetModules();
    const mod = await import('./useTheme');
    return mod.useTheme();
}

describe('useTheme', () => {
    beforeEach(() => {
        vi.restoreAllMocks();
    });

    it('defaults to dark with .dark mirrored and the dark theme-color', async () => {
        const t = await load();
        expect(t.mode.value).toBe('dark');
        expect(t.resolved.value).toBe('dark');
        expect(html().classList.contains('dark')).toBe(true);
        expect(html().hasAttribute('data-theme')).toBe(false);
        expect(themeColor()).toBe('#09070f');
    });

    it('restores a stored light mode', async () => {
        localStorage.setItem('theme', 'light');
        const t = await load();
        expect(t.resolved.value).toBe('light');
        expect(html().dataset.theme).toBe('light');
        expect(html().classList.contains('dark')).toBe(false);
        expect(themeColor()).toBe('#f0edf7');
    });

    it.each(['blue', ''])('treats the unknown stored value %j as dark', async (value) => {
        localStorage.setItem('theme', value);
        const t = await load();
        expect(t.mode.value).toBe('dark');
        expect(t.resolved.value).toBe('dark');
    });

    it('setMode persists and applies', async () => {
        const t = await load();
        t.setMode('light');
        expect(localStorage.getItem('theme')).toBe('light');
        expect(html().dataset.theme).toBe('light');
        expect(t.resolved.value).toBe('light');
    });

    it('system mode follows the OS, including live changes', async () => {
        mockMatchMedia({ [LIGHT_QUERY]: true });
        const t = await load();
        t.setMode('system');
        expect(t.resolved.value).toBe('light');
        expect(html().dataset.theme).toBe('light');

        setMediaQuery(LIGHT_QUERY, false);
        expect(t.resolved.value).toBe('dark');
        expect(html().classList.contains('dark')).toBe(true);
        expect(themeColor()).toBe('#09070f');
    });

    it('ignores OS changes in explicit modes', async () => {
        const t = await load();
        t.setMode('dark');
        setMediaQuery(LIGHT_QUERY, true);
        expect(t.resolved.value).toBe('dark');
        expect(html().hasAttribute('data-theme')).toBe(false);
    });

    it('toggle flips to the explicit opposite of the resolved theme', async () => {
        mockMatchMedia({ [LIGHT_QUERY]: true });
        localStorage.setItem('theme', 'system');
        const t = await load();
        expect(t.resolved.value).toBe('light');
        t.toggle();
        expect(t.mode.value).toBe('dark');
        expect(t.resolved.value).toBe('dark');
    });

    it('survives localStorage throwing', async () => {
        vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
            throw new Error('blocked');
        });
        vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
            throw new Error('blocked');
        });
        const t = await load();
        expect(t.resolved.value).toBe('dark');
        t.setMode('light');
        expect(html().dataset.theme).toBe('light');
    });
});

describe('initTheme (app boot)', () => {
    it('follows OS changes in system mode without any component calling useTheme', async () => {
        mockMatchMedia({ [LIGHT_QUERY]: false });
        localStorage.setItem('theme', 'system');
        vi.resetModules();
        const { initTheme } = await import('./useTheme');
        initTheme();
        expect(html().classList.contains('dark')).toBe(true);

        setMediaQuery(LIGHT_QUERY, true);
        expect(html().dataset.theme).toBe('light');
        expect(themeColor()).toBe('#f0edf7');
    });
});

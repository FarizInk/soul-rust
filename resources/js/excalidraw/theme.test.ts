import { describe, expect, it, vi } from 'vitest';
import { applyTheme } from './theme';

describe('applyTheme (Excalidraw pages)', () => {
    it('switches the whole document to light, not just the .dark class', () => {
        document.documentElement.classList.add('dark');
        applyTheme(false);
        expect(document.documentElement.dataset.theme).toBe('light');
        expect(document.documentElement.classList.contains('dark')).toBe(false);
        expect(document.querySelector('meta[name="theme-color"]')?.getAttribute('content')).toBe('#f0edf7');
        expect(localStorage.getItem('theme')).toBe('light');
    });

    it('switches back to dark', () => {
        applyTheme(false);
        applyTheme(true);
        expect(document.documentElement.hasAttribute('data-theme')).toBe(false);
        expect(document.documentElement.classList.contains('dark')).toBe(true);
        expect(localStorage.getItem('theme')).toBe('dark');
    });

    it('still applies when storage is blocked', () => {
        vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
            throw new Error('blocked');
        });
        expect(() => applyTheme(false)).not.toThrow();
        expect(document.documentElement.dataset.theme).toBe('light');
    });
});
